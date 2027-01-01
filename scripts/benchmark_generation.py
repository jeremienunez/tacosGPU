#!/usr/bin/env python3
"""Measure the pinned CPU engine on Linux or one attached Android phone."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

from generation import device, report
from generation.workload import ROOT, CASES, case


def build(android):
    target = "aarch64-linux-android" if android else None
    cmd = ["cargo", "build", "--release", "--locked", "--offline", "-p", "tacosgpu-bench",
           "--bin", "generation", "--message-format=json"]
    if target:
        cmd.extend(["--target", target])
    lines = subprocess.check_output(cmd, cwd=ROOT, text=True).splitlines()
    binary, = [Path(msg["executable"]) for msg in map(json.loads, lines)
               if msg.get("executable") and msg["target"]["name"] == "generation"]
    sha = device.shell("git", "-C", ROOT, "rev-parse", "HEAD")
    dirty = bool(device.shell("git", "-C", ROOT, "status", "--porcelain"))
    return binary, dict(git_sha=sha, git_dirty=dirty, rustc=device.shell("rustc", "--version"),
                        build_target=target or "native", runtime_bytes=binary.stat().st_size,
                        binary_sha=hashlib.sha256(binary.read_bytes()).hexdigest())


def phases(profile):
    if profile == "sustained":
        deadline = time.monotonic() + 1800
        while time.monotonic() < deadline:
            yield "sustained"
    elif profile == "comparison":
        yield from report.COMPARISON
    else:
        yield "first"


def measure(base, phase, index, reference, command, sample):
    before, level = sample()
    row = dict(base, **report.empty(), phase=phase, run=index, error=None, battery_start_pct=level,
               started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
               temperature_start_c=before, temperature_end_c=None, valid_quality=None)
    cmd, env = command
    try:
        # Keep stderr attached so IDs are visible before the next step finishes.
        result = subprocess.run(cmd, env=env, input=reference.text, stdout=subprocess.PIPE,
                                timeout=3600, check=True)
        report.check(row, json.loads(result.stdout), reference)
    except subprocess.CalledProcessError as error:
        row["error"] = f"worker exit {error.returncode}"
    except (OSError, subprocess.TimeoutExpired) as error:
        row["error"] = type(error).__name__
    except (ValueError, KeyError, TypeError) as error:
        row["error"] = f"invalid trial: {error}"
    row["temperature_end_c"], row["battery_end_pct"] = sample()
    return row


def run(args):
    reference = case(args.prompt_id)
    # Nothing here bounds a context: the model file does, when the worker opens it.
    if args.max_new_tokens < 1 or len(reference.prompt) + args.max_new_tokens > args.context:
        raise ValueError("need a context with room for the prompt and one ID or more")
    if not args.model.is_file() or args.model.stat().st_size != reference.model_bytes:
        raise ValueError("expected pinned model file")
    if args.adb and args.cold_file:
        raise ValueError("--cold-file requires a local Linux model")
    if args.adb:
        with args.model.open("rb") as file:
            if hashlib.file_digest(file, "sha256").hexdigest() != reference.model_sha:
                raise ValueError("refusing to transfer unverified model")
    info, sample = device.android() if args.adb else device.linux()
    binary, version = build(args.adb)
    base = dict(**info, **version, profile=args.profile, cap_4gb=args.cap_4gb,
                context=args.context, prompt_id=args.prompt_id, max_new_tokens=args.max_new_tokens,
                backend="cpu", requested_threads=args.threads, sampling="greedy",
                activation_dtype="f32", kv_dtype="f32", model="Bonsai-1.7B-Q1_0",
                model_revision="210a9e99f79cb184909d49595906526eb2b3dd9a",
                model_sha=reference.model_sha, model_bytes=reference.model_bytes,
                browser=None, gpu_alloc_peak_bytes=None, joules_per_token=None,
                notes="Fresh process per trial. File cache measured where available. Reference ID check only.")
    args.output.mkdir(parents=True, exist_ok=False)
    rows = []
    with device.command(args, binary, reference) as command:
        for i, phase in enumerate(phases(args.profile), 1):
            print(f"{phase} {i}", file=sys.stderr, flush=True)
            base["file_cache_bytes_before"] = None if args.adb else device.cached_bytes(
                args.model, args.cold_file and i == 1)
            row = measure(base, phase, i, reference, command, sample)
            rows.append(row)
            report.export(args.output, rows)
            if row["error"]:
                raise ValueError(row["error"])
    if args.profile == "comparison":
        summary = report.summarize(rows)
        (args.output / "summary.json").write_text(json.dumps(summary, indent=2, allow_nan=False) + "\n")
    print(args.output)


def threads(value):
    if not value.isascii() or not value.isdecimal() or not 1 <= int(value) <= 4:
        raise argparse.ArgumentTypeError("expected --threads 1..4")
    return int(value)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", default=os.environ.get("TACOSGPU_BONSAI_GGUF"), type=Path,
                        required="TACOSGPU_BONSAI_GGUF" not in os.environ)
    parser.add_argument("--output", type=Path, required=True, help="new directory for JSON and CSV")
    parser.add_argument("--threads", type=threads, help="1..4 including caller (default: automatic)")
    parser.add_argument("--context", type=int, default=512)
    parser.add_argument("--max-new-tokens", type=int, default=128)
    parser.add_argument("--prompt-id", choices=CASES, default=CASES[0])
    parser.add_argument("--profile", choices=["once", "comparison", "sustained"], default="once")
    parser.add_argument("--cold-file", action="store_true",
                        help="evict only this local model and verify with fincore before first trial")
    parser.add_argument("--adb", action="store_true", help="run on the only USB phone")
    parser.add_argument("--cap-4gb", action="store_true", help="require a 4,000,000,000 byte address limit")
    try:
        run(parser.parse_args())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        sys.exit(f"benchmark failed: {error}")


if __name__ == "__main__":
    main()
