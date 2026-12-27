"""Paired CPU generation on one USB phone. See README.md for staging."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

from monitor import adb, remote, snapshot, stop, utc

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from generation import device, report, workload


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def schedule(control="scalar", candidate="panel4"):
    require((control, candidate) in (("scalar", "panel4"), ("panel4", "pool")), "bad modes")
    for pair in range(1, 9):
        for kernel in ((candidate, control) if pair % 2 else (control, candidate)):
            yield pair, kernel


def maximum(samples, field):
    return max((s[field] for s in samples if s[field] is not None), default=None)


def watch(process, folder, path):
    samples = []
    start = time.monotonic()
    with path.open("x") as file:
        while process.poll() is None:
            s = snapshot(folder)
            s["elapsed_s"] = round(time.monotonic() - start, 3)
            file.write(json.dumps(s) + "\n")
            file.flush()
            if s["pid"] and s["threads"] and s["cap"] is not None:
                samples.append(s)
                if (s["cap"] != 4_000_000_000 or s["affinity"] != "4-7"
                        or (s["thermal"] or 0) >= 2 or (s["sensor_status"] or 0) >= 2
                        or (s["available_bytes"] or 0) < 700_000_000 or s["elapsed_s"] > 420):
                    stop(folder, s["pid"])
                    raise ValueError("worker safety or configuration check failed")
            try:
                process.wait(timeout=2.8)
            except subprocess.TimeoutExpired:
                continue
    require(process.returncode == 0, f"worker exit {process.returncode}")
    require(maximum(samples, "threads") == 4, "four-thread configuration not observed")
    return samples


def trial(folder, out, ref, row):
    pair, kernel = row["pair"], row["kernel_variant"]
    start = snapshot(folder)
    require(start["thermal"] == 0 and not start["pid"] and start["available_bytes"] > 1_000_000_000,
            "device not ready")
    row.update(started_utc=utc(), temperature_start_c=start["battery_c"],
               battery_start_pct=start["charge_pct"])
    audit = "TG_SCORE_AUDIT=1" if pair == 1 else ""
    cmd = (f"cd {folder} && ulimit -v 3906250 && export TACOSGPU_CAP_4GB=1 TG_KERNEL={kernel} {audit}"
           " && exec taskset f0 ./generation model 512 128")
    prefix = out / f"{pair}-{kernel}"
    print(row["started_utc"], row["phase"], pair, kernel, flush=True)
    with prefix.with_suffix(".json").open("xb") as packet, prefix.with_suffix(".log").open("xb") as trace:
        p = subprocess.Popen(["adb", "-d", "shell", "-T", cmd], stdin=subprocess.PIPE,
                             stdout=packet, stderr=trace)
        p.stdin.write(ref.text)
        p.stdin.close()
        try:
            samples = watch(p, folder, prefix.with_suffix(".jsonl"))
        finally:
            if p.poll() is None:
                stop(folder, snapshot(folder)["pid"])
                p.wait(timeout=10)
    end = snapshot(folder)
    report.check(row, json.loads(prefix.with_suffix(".json").read_bytes()), ref)
    lines = prefix.with_suffix(".log").read_text().splitlines()
    ids = [int(s[6:]) for s in lines if s.startswith("token ")]
    hashes = [s[7:] for s in lines if s.startswith("scores ")]
    calls = [s for s in lines if s.startswith("projections ")]
    require(len(ids) == 128 and row["output_ids"] == ids and row["stop_reason"] == "limit",
            "expected complete matching ID stream")
    require(calls == [f"projections {28*7*(15+128)} 128"], "incomplete projection coverage")
    require(len(hashes) == (128 if pair == 1 else 0), "unexpected score audit count")
    row.update(temperature_end_c=end["battery_c"], battery_end_pct=end["charge_pct"],
               peak_cpu_c=maximum(samples, "cpu_c"), peak_gpu_c=maximum(samples, "gpu_c"),
               peak_skin_c=maximum(samples, "skin_c"), peak_thermal=maximum(samples, "thermal"),
               peak_sensor_status=maximum(samples, "sensor_status"), swap_bytes=maximum(samples, "swap_bytes"),
               observed_threads=maximum(samples, "threads"), active_samples=len(samples),
               block_projections=28*7*143, head_projections=128,
               request_tps=128000/row["request_ms"], load_and_request_tps=128000/(row["request_ms"]+row["load_ms"]))
    return hashes


def run(args, control="scalar", candidate="panel4", after_trial=None):
    folder, out = remote(args.remote), args.output
    ref = workload.case("even-numbers")
    info, _ = device.android()
    digest = hashlib.sha256(args.binary.read_bytes()).hexdigest()
    require(adb(f"sha256sum {folder}/generation").split()[0] == digest, "wrong executable")
    require(adb(f"sha256sum {folder}/model").split()[0] == ref.model_sha, "wrong model")
    base = dict(**info, model_sha=ref.model_sha, model="Bonsai-1.7B-Q1_0", model_bytes=ref.model_bytes,
                git_sha=device.shell("git", "-C", ROOT, "rev-parse", "HEAD"), binary_sha=digest,
                model_revision="210a9e99f79cb184909d49595906526eb2b3dd9a", sampling="greedy",
                build_target="aarch64-linux-android", rustc=device.shell("rustc", "--version"),
                threads=4, cpus="4-7", backend="cpu", kv_dtype="f32", activation_dtype="f32",
                context=512, max_new_tokens=128, cap_4gb=True, prompt_id="even-numbers",
                file_cache_bytes_before=None, profile="paired-full" if candidate == "panel4" else "thread-reuse", error=None)
    out.mkdir(parents=True, exist_ok=False)
    raw = out / "raw"
    raw.mkdir()
    rows = []
    audit = None
    for i, (pair, kernel) in enumerate(schedule(control, candidate), 1):
        row = dict(base, pair=pair, kernel_variant=kernel, run=i, score_audit=pair == 1,
                   phase="warmup" if pair <= 3 else "measured")
        try:
            fingerprints = trial(folder, raw, ref, row)
            if after_trial is not None:
                after_trial(raw, row)
            if rows:
                require(row["output_ids"] == rows[0]["output_ids"], "different output IDs")
            if pair == 1:
                if audit is not None:
                    require(audit == fingerprints, "different score fingerprints")
                audit = fingerprints
            print("ok", kernel, row["decode_tps"], row["ttft_ms"], row["peak_cpu_c"], flush=True)
        except Exception as exc:
            row["error"] = str(exc)
            raise
        finally:
            rows.append(row)
            report.export(out, rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("remote")
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    run(parser.parse_args())
