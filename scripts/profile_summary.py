#!/usr/bin/env python3
"""Read two first-block JSON reports and print one CSV summary per operator."""
import argparse
import csv
import json
from pathlib import Path
import statistics
import sys

from generation.workload import case

COLUMNS = ["query", "key", "value", "output", "gate", "up", "down", "attention"]


def check(row, visible):
    if (row["visible"] != visible or row["model_sha"] != case("even-numbers").model_sha
            or row["block"] != 0 or row["bit_exact"] is not True
            or row["prompt_id"] != "even-numbers-cycled" or row["backend"] != "scalar-f32"
            or row["columns"] != COLUMNS or row["threads"] != 1):
        raise ValueError("unexpected workload or failed comparison")
    if (row["kv_bytes"] != visible * 8192 or row["state_bytes"] != 8192
            or row["work_bytes"] != 91136 + 4 * visible or row["verification_bytes"] != 16384):
        raise ValueError("unexpected component sizes")
    timings(row)
    if "panel4" in row:
        panel = row["panel4"]
        if not isinstance(panel, dict) or panel.get("order") != "alternating-scalar-first":
            raise ValueError("unexpected kernel order")
        timings(panel)


def timings(row):
    for field, count in (("warmup_ns", 3), ("measured_ns", 5)):
        if len(row[field]) != count:
            raise ValueError("incomplete series")
        for sample in row[field]:
            if len(sample) != len(COLUMNS) or any(type(n) is not int or n <= 0 for n in sample):
                raise ValueError("invalid duration")


def summarize(short, long, output):
    check(short, 32)
    check(long, 512)
    if short["arch"] != long["arch"]:
        raise ValueError("different architectures")
    paired = "panel4" in short
    if paired != ("panel4" in long):
        raise ValueError("both profiles must use the same kernels")
    writer = csv.writer(output)
    extra = ["panel4_median_ns", "panel4_mad_ns", "scalar_over_panel4"] if paired else []
    writer.writerow(["visible", "operator", "median_ns", "mad_ns", "kv_bytes", "state_bytes",
                     "work_bytes", "verification_bytes", "rss_peak_bytes", "arch", "model_sha", *extra])
    for row in (short, long):
        baseline = stats(row)
        candidate = stats(row["panel4"]) if paired else {}
        for name, (middle, mad) in baseline.items():
            ratio = [*candidate[name], middle / candidate[name][0]] if paired else []
            writer.writerow([row["visible"], name, middle, mad, row["kv_bytes"], row["state_bytes"],
                             row["work_bytes"], row["verification_bytes"], row["rss_peak_bytes"],
                             row["arch"], row["model_sha"], *ratio])


def stats(row):
    samples = row["measured_ns"]
    # Sum per trial before taking the median.
    series = list(zip(*samples)) + [[sum(trial[:7]) for trial in samples]]
    result = {}
    for name, values in zip(COLUMNS + ["projections"], series):
        middle = statistics.median(values)
        result[name] = middle, statistics.median(abs(value - middle) for value in values)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("short", type=Path)
    parser.add_argument("long", type=Path)
    args = parser.parse_args()
    try:
        summarize(json.loads(args.short.read_bytes()), json.loads(args.long.read_bytes()), sys.stdout)
    except (ValueError, KeyError, TypeError, OSError) as exc:
        sys.exit(f"profile summary failed: {exc}")


if __name__ == "__main__":
    main()
