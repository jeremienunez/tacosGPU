"""Verify and summarize the complete Android campaign, excluding all warm-ups."""
import hashlib
import json
import math
from pathlib import Path
import re
import statistics
import sys

from run import report, require, schedule, workload

# Prior 128-ID list checked against the separate F32 replay, see s2-generation.
ID_SHA = "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4"
FIELDS = ("load_ms", "ttft_ms", "prefill_tps", "decode_tps", "ms_per_token",
          "request_ms", "request_tps", "load_and_request_tps", "rss_peak_bytes")


def verify(raw, rows, control="scalar", candidate="panel4"):
    reference = workload.case("even-numbers")
    require(len(rows) == 16, "incomplete campaign")
    audit = []
    for index, (row, (pair, kernel)) in enumerate(zip(rows, schedule(control, candidate)), 1):
        require((row["pair"], row["kernel_variant"], row["run"]) == (pair, kernel, index),
                "unexpected kernel or order")
        require(row["phase"] == ("warmup" if pair <= 3 else "measured")
                and row["score_audit"] == (pair == 1) and not row["error"], "invalid phase")
        for key in ("binary_sha", "git_sha", "model_sha", "device_id", "kv_dtype", "activation_dtype",
                    "prompt_id", "sampling", "cpus", "os", "arch"):
            require(row[key] == rows[0][key], f"changed {key}")
        require(row["model_sha"] == reference.model_sha and row["context"] == 512
                and row["max_new_tokens"] == 128 and row["prompt_id"] == "even-numbers"
                and row["threads"] == row["observed_threads"] == 4 and row["cpus"] == "4-7"
                and row["peak_thermal"] == row["peak_sensor_status"] == 0
                and row["cap_4gb"], "unexpected workload or environment")
        path = raw / f"{pair}-{kernel}"
        packet = json.loads(path.with_suffix(".json").read_bytes())
        checked = dict(cap_4gb=True, file_cache_bytes_before=None, max_new_tokens=128)
        report.check(checked, packet, reference)
        require(all(row[k] == v for k, v in checked.items()), "raw packet mismatch")
        require(len(row["output_ids"]) == 128 and row["stop_reason"] == "limit", "short output")
        ids = " ".join(map(str, row["output_ids"])).encode("ascii")
        require(hashlib.sha256(ids).hexdigest() == ID_SHA, "prior F32 replay differs")
        lines = path.with_suffix(".log").read_text().splitlines()
        require([line for line in lines if line.startswith("token ")] ==
                [f"token {n}" for n in row["output_ids"]], "trace mismatch")
        require(lines[-1] == "projections 28028 128" and row["block_projections"] == 28028
                and row["head_projections"] == 128, "projection count")
        hashes = [line[7:] for line in lines if line.startswith("scores ")]
        require(len(hashes) == (128 if pair == 1 else 0), "score audit present in timing or missing")
        if pair == 1:
            require(all(re.fullmatch("[0-9a-f]{64}", h) for h in hashes), "bad SHA-256")
            audit.append(hashes)
        require(math.isclose(row["request_tps"], 128000 / row["request_ms"]) and
                math.isclose(row["load_and_request_tps"], 128000 / (row["load_ms"] + row["request_ms"])),
                "wall rate")
        samples = [json.loads(s) for s in path.with_suffix(".jsonl").read_text().splitlines()]
        active = [s for s in samples if s["pid"] and s["threads"] and s["cap"] is not None]
        require(len(active) == row["active_samples"] and max(s["threads"] for s in active) == 4
                and all(s["affinity"] == "4-7" and s["cap"] == 4000000000 for s in active),
                "missing or wrong process limits")
    require(audit[0] == audit[1], "different score fingerprints")


def distribution(values):
    center = statistics.median(values)
    return dict(median=center, mad=statistics.median(abs(v-center) for v in values),
                minimum=min(values), maximum=max(values))


def summarize(rows, control="scalar", candidate="panel4"):
    by_mode = {}
    for kernel in (control, candidate):
        kept = [row for row in rows if row["kernel_variant"] == kernel and row["phase"] == "measured"]
        require([r["pair"] for r in kept] == [4, 5, 6, 7, 8], "unmatched observations")
        by_mode[kernel] = kept
    ratios = {}
    for name in ("prefill_tps", "decode_tps", "request_tps", "load_and_request_tps"):
        a = [r[name] for r in by_mode[control]]
        b = [r[name] for r in by_mode[candidate]]
        ratios[name] = dict(ratio_of_medians=statistics.median(b)/statistics.median(a),
                            paired_ratios=distribution([y/x for x, y in zip(a, b)]))
    samples = {k: {key: distribution([row[key] for row in trials]) for key in FIELDS}
               for k, trials in by_mode.items()}
    return dict(warmup_pairs=3, measured_pairs=5, matched_score_rows=128, vocabulary=151669,
                verified_output_sha256=ID_SHA, samples=samples, speedups=ratios)


if __name__ == "__main__":
    root = Path(sys.argv[1])
    trials = json.loads((root / "runs.json").read_bytes())
    verify(root / "raw", trials)
    print(json.dumps(summarize(trials), indent=2, allow_nan=False))
