"""Recompute the OnePlus medians from the archived, prompt-free measurements.

One median comes from one session: three warm-ups then five timed calls.
A pilot (two calls) or an incomplete session never yields a median, and
rows of different sessions are never pooled.
"""
import csv
import sys
from math import isclose, isfinite
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent
INPUT_SHA = "7f4f92712037f2dc7d3ed5e3db0cfbf2143ac8031bfde9f345e2009d4e8e3400"
OUTPUT_SHA = "6479eba993626ad96bab60f4d2217808a30d34fa4fc00af5c47309296c72bbde"
PILOT = ["pilot"] * 2
SERIES = ["warmup"] * 3 + ["timed"] * 5
MEDIANS = ("ttft_ms", "prefill_tps", "decode_tps", "elapsed_ms")
POSITIVE = ("ttft_ms", "prefill_ms", "decode_tps", "elapsed_ms", "peak_gpu_buffers_bytes")


def check_row(row):
    if (row["stop"] != "limit" or row["input_ids"] != "128" or row["output_ids"] != "128"
            or row["output_sha256"] != OUTPUT_SHA or row["input_sha256"] != INPUT_SHA
            or row["exact_rtx"] != "True" or row["compute"] != "BitGPU WebGPU"
            or row["loader"] != "TacosGPU PTQ1_0"):
        raise ValueError("Unmatched case")
    for field in POSITIVE:
        value = float(row[field])
        if not isfinite(value) or value <= 0:
            raise ValueError("Invalid measurement")
    if not isclose(float(row["prefill_tps"]), 128000 / float(row["prefill_ms"]), abs_tol=0.00001):
        raise ValueError("Invalid prefill")
    if float(row["ttft_ms"]) + 127000 / float(row["decode_tps"]) > float(row["elapsed_ms"]) + 0.02:
        raise ValueError("Invalid elapsed time")


def reduce(rows):
    """Return (session, size, charge, medians or None) for each session, in file order."""
    sessions = {}
    for row in rows:
        sessions.setdefault(row["session"], []).append(row)
    out = []
    for name, group in sessions.items():
        if len({(r["size"], r["charge_pct"]) for r in group}) != 1:
            raise ValueError("Mixed sessions")
        phases = [r["phase"] for r in group]
        if phases not in (PILOT, SERIES):
            raise ValueError("Missing or repeated trial")
        if [int(r["run"]) for r in group] != list(range(1, len(group) + 1)):
            raise ValueError("Unexpected trial order")
        for row in group:
            check_row(row)
        timed = [r for r in group if r["phase"] == "timed"]
        medians = [median(float(r[k]) for r in timed) for k in MEDIANS] if timed else None
        out.append((name, group[0]["size"], group[0]["charge_pct"], medians))
    return out


def refuses(rows):
    """Self-check: a series short of one call, or two pooled sessions, must be refused."""
    series = next(n for n, _, _, m in reduce(rows) if m)
    short = [r for r in rows if not (r["session"] == series and r["run"] == "8")]
    pooled = [dict(r, session="pooled") for r in rows]
    for bad in (short, pooled):
        try:
            reduce(bad)
        except ValueError:
            continue
        return False
    return True


if __name__ == "__main__":
    with (ROOT / "oneplus.csv").open(newline="", encoding="utf-8") as file:
        data = list(csv.DictReader(file))
    if not refuses(data):
        sys.exit("A partial or pooled series was accepted")
    print("session,model,charge_pct," + ",".join(MEDIANS))
    for name, size, charge, medians in reduce(data):
        print(name, size + "B", charge, *(medians or ["pilot"]), sep=",")
