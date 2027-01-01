"""The verdict of each condition under the rule of criteria.md.

    python3 judge.py DATA/MODEL... > verdicts.csv

A folder holds the two tables of one model, as tables.py writes them. Every threshold of the
rule is in this file and nowhere else.
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

from intervals import bounds, weights

BANDS = {"first": (0, 2048), "long": (2048, 8192), "longest": (8192, 1 << 30)}
AGREEMENT, LOSS, LOST = 0.985, 0.002, 0.01
REFERENCE, YARDSTICK = "f32", "a8"
HEAD = ("model", "condition", "band", "positions", "agreement", "agreement_low", "agreement_asked", "loss", "loss_high", "over_yardstick_high",
        "clear_misses", "cost", "numbers_known", "numbers_lost", "numbers_gained", "verdict")


def read(path):
    with open(path, newline="") as file:
        return list(csv.DictReader(file))


def sums(rows, band):
    """For each condition, the blocks of a band in one order, and the text of each block."""
    low, high = BANDS[band]
    found = defaultdict(dict)
    for row in rows:
        if low <= int(row["start"]) < high:
            found[row["condition"]][row["text"], int(row["start"])] = row
    places = sorted(next(iter(found.values()), ()))
    if any(sorted(blocks) != places for blocks in found.values()):
        raise ValueError(f"{band}: a condition does not cover the blocks of the others")
    take = lambda blocks, name: np.array([float(blocks[place][name]) for place in places])
    return [text for text, _ in places], {
        condition: {name: take(blocks, name) for name in ("positions", "same", "loss", "clear_misses", "cost")}
        for condition, blocks in found.items()}


def recalled(rows):
    """For each condition: the numbers that the reference finds, those it loses and gains."""
    found = defaultdict(dict)
    for row in rows:
        found[row["condition"]][row["text"]] = [int(row[name]) for name in ("known", "lost", "gained")]
    if len({frozenset(texts) for texts in found.values()}) > 1:
        raise ValueError("a condition was not asked the numbers of the others")
    return {name: tuple(map(sum, zip(*texts.values()))) for name, texts in found.items()}


def verdict(bands, lost, known, lost_by_yardstick):
    """`bands` gives, for each band: the lowest agreement and the one that is asked, the highest
    loss, and the highest loss over the yardstick."""
    if not all(agreement >= asked and loss <= LOSS for agreement, asked, loss, _ in bands):
        return "no"
    if not known:
        return "numbers not asked"
    if lost > LOST * known:
        return "no"
    unseen = all(over <= 0 for *_, over in bands) and lost <= lost_by_yardstick
    return "unseen" if unseen else "acceptable"


def judged(losses, recall):
    numbers, lines, seen = recalled(recall), defaultdict(list), defaultdict(list)
    for band in BANDS:
        texts, found = sums(losses, band)
        if not texts:
            continue
        drawn, yardstick = weights(texts), found[YARDSTICK]
        # A cache is not asked for more than what the product accepts of the activations.
        asked = min(AGREEMENT, bounds(drawn, yardstick["same"], yardstick["positions"])[1])
        for condition, part in found.items():
            count = part["positions"]
            agreement, low, _ = bounds(drawn, part["same"], count)
            loss, _, high = bounds(drawn, part["loss"], count)
            over = bounds(drawn, part["loss"] - yardstick["loss"], count)[2]
            seen[condition].append((low, asked, high, over))
            lines[condition].append((band, int(count.sum()), f"{agreement:.6f}", f"{low:.6f}", f"{asked:.6f}", f"{loss:.5g}",
                                     f"{high:.5g}", f"{over:+.5g}", int(part["clear_misses"].sum()), f"{part['cost'].sum() / count.sum():+.2g}"))
    for condition, bands in lines.items():
        known, lost, gained = numbers.get(condition, (0, 0, 0))
        found = verdict(seen[condition], lost, known, numbers.get(YARDSTICK, (0, 0, 0))[1])
        for line in bands:
            yield condition, *line, known, lost, gained, found


if __name__ == "__main__":
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(HEAD)
    for folder in map(Path, sys.argv[1:]):
        out.writerows((folder.name, *line) for line in judged(read(folder / "losses.csv"), read(folder / "recall.csv")))
