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
    writer = csv.writer(output)
    writer.writerow(["visible", "operator", "median_ns", "mad_ns", "kv_bytes", "state_bytes",
                     "work_bytes", "verification_bytes", "rss_peak_bytes", "arch", "model_sha"])
    for row in (short, long):
        samples = row["measured_ns"]
        # Add each trial's seven durations first. Summing medians can give a
        # different answer, even with no outliers.
        series = list(zip(*samples)) + [[sum(trial[:7]) for trial in samples]]
        for name, values in zip(COLUMNS + ["projections"], series):
            middle = statistics.median(values)
            mad = statistics.median(abs(value - middle) for value in values)
            writer.writerow([row["visible"], name, middle, mad, row["kv_bytes"], row["state_bytes"],
                             row["work_bytes"], row["verification_bytes"], row["rss_peak_bytes"],
                             row["arch"], row["model_sha"]])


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
