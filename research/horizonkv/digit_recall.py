#!/usr/bin/env python3
"""Count, in a RULER receipt of HorizonKV, the long numbers each cache fails to return.

Usage: python3 -I digit_recall.py RECEIPT.json [RECEIPT.json ...] > digit_recall.csv

A receipt is a file of their repository (reports/v090_ruler_longbench_v2_*.json): it is
read as data and nothing of that repository is run. The settings of each arm are copied
as the receipt gives them: `archived` is the share of the cache that has a cold archive.
A number is missed when the answer does not hold it whole; it is "almost right" when the
answer holds another number that starts with the same digits.
"""
import csv
import json
import re
import sys

DIGITS = 7   # the length of the numbers RULER hides in the text
SHARED = 4   # leading digits an almost-right answer shares with the expected number
NUMBER = re.compile(rf"\d{{{SHARED},}}")
FIELDS = ("model", "arm", "archived", "cold_code", "residual", "prefill", "numbers", "missed",
          "missed_almost_right")
SETTINGS = ("l4_frac", "cold_quant", "value_residual", "prefill_mode")


def expected(row):
    return [str(gold) for gold in row["gold"] if re.fullmatch(rf"\d{{{DIGITS}}}", str(gold))]


def count(arm):
    numbers = missed = almost = 0
    for row in arm["ruler"]:
        answer = str(row["prediction"])
        for gold in expected(row):
            numbers += 1
            if gold in answer:
                continue
            missed += 1
            almost += any(found.startswith(gold[:SHARED]) for found in NUMBER.findall(answer))
    return numbers, missed, almost


def main(paths):
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(FIELDS)
    for path in paths:
        with open(path, encoding="utf-8") as file:
            receipt = json.load(file)
        for model in receipt["models"]:
            for name, arm in model["arms"].items():
                settings = (arm["config"].get(key, "") for key in SETTINGS)
                out.writerow((model["model_id"], name, *settings, *count(arm)))


if __name__ == "__main__":
    main(sys.argv[1:])
