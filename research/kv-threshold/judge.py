"""The verdict of each condition under the rule of criteria.md.

    python3 judge.py DATA/MODEL... > verdicts.csv
    python3 judge.py --far DATA/MODEL... > far.csv

A folder holds the tables of one model, as tables.py writes them. With `--far`, the long texts
of the second stage, one by one. Every threshold of the rule is in this file and nowhere else.
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

from intervals import bounds, weights

# The long texts of the second stage are judged from FAR on.
FAR, END = 8192, 1 << 30
BANDS = {"first": (0, 2048), "long": (2048, FAR)}
AGREEMENT, LOSS, LOST = 0.985, 0.002, 0.01
REFERENCE, YARDSTICK = "f32", "a8"
HEAD = ("model", "condition", "band", "positions", "agreement", "agreement_low", "agreement_asked", "loss", "loss_high",
        "loss_allowed", "over_yardstick_high", "clear_misses", "cost", "numbers_known", "numbers_lost", "numbers_gained", "verdict")
FAR_HEAD = ("model", "condition", "text", "positions", "agreement", "agreement_asked", "loss", "loss_allowed", "clear_misses",
            "cost", "verdict")
SUMS = ("positions", "same", "loss", "clear_misses", "cost")


def read(path):
    with open(path, newline="") as file:
        return list(csv.DictReader(file))


def sums(rows, low, high):
    """For each condition, the blocks of a band in one order, and the text of each block."""
    found = defaultdict(dict)
    for row in rows:
        if low <= int(row["start"]) < high:
            found[row["condition"]][row["text"], int(row["start"])] = row
    places = sorted(next(iter(found.values()), ()))
    if any(sorted(blocks) != places for blocks in found.values()):
        raise ValueError(f"{low} to {high}: a condition does not cover the blocks of the others")
    take = lambda blocks, name: np.array([float(blocks[place][name]) for place in places])
    return [text for text, _ in places], {
        condition: {name: take(blocks, name) for name in SUMS}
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
    loss and the one that is allowed, and the highest loss over the yardstick. `known` is None
    when no number was asked."""
    if not all(agreement >= asked and loss <= allowed for agreement, asked, loss, allowed, _ in bands):
        return "no"
    if not known:
        return "numbers not asked" if known is None else "numbers not found"
    if lost > max(LOST * known, lost_by_yardstick):
        return "no"
    # A default is held to the thresholds themselves, whatever the activations lose.
    full = all(agreement >= AGREEMENT and loss <= LOSS for agreement, _, loss, *_ in bands)
    unseen = full and all(over <= 0 for *_, over in bands) and lost <= lost_by_yardstick
    return "unseen" if unseen else "acceptable"


def judged(losses, recall):
    numbers, lines, seen = recalled(recall), defaultdict(list), defaultdict(list)
    for band, (start, end) in BANDS.items():
        texts, found = sums(losses, start, end)
        if not texts:
            raise ValueError(f"{band}: no block was read")
        drawn, yardstick = weights(texts), found[YARDSTICK]
        # A cache is not asked for more than what the product accepts of the activations.
        asked = min(AGREEMENT, bounds(drawn, yardstick["same"], yardstick["positions"])[1])
        allowed = max(LOSS, bounds(drawn, yardstick["loss"], yardstick["positions"])[2])
        for condition, part in found.items():
            count = part["positions"]
            agreement, low, _ = bounds(drawn, part["same"], count)
            loss, _, high = bounds(drawn, part["loss"], count)
            over = bounds(drawn, part["loss"] - yardstick["loss"], count)[2]
            seen[condition].append((low, asked, high, allowed, over))
            lines[condition].append((band, int(count.sum()), f"{agreement:.6f}", f"{low:.6f}", f"{asked:.6f}", f"{loss:.5g}",
                                     f"{high:.5g}", f"{allowed:.5g}", f"{over:+.5g}", int(part["clear_misses"].sum()),
                                     f"{part['cost'].sum() / count.sum():+.2g}"))
    for condition, bands in lines.items():
        known, lost, gained = numbers.get(condition, (None, 0, 0))
        found = verdict(seen[condition], lost, known, numbers.get(YARDSTICK, (0, 0, 0))[1])
        for line in bands:
            yield condition, *line, known or 0, lost, gained, found


def far(losses):
    """The long texts, from FAR on. Two of them give no margin: each one has to hold by itself,
    on its own means, and the activations are read on that same text."""
    texts, found = sums(losses, FAR, END)
    for text in sorted(set(texts)):
        blocks = np.array([name == text for name in texts])
        parts = {condition: {name: values[name][blocks].sum() for name in SUMS} for condition, values in found.items()}
        own = parts[YARDSTICK]
        asked, allowed = min(AGREEMENT, own["same"] / own["positions"]), max(LOSS, own["loss"] / own["positions"])
        for condition, part in parts.items():
            count = part["positions"]
            agreement, loss = part["same"] / count, part["loss"] / count
            yield (condition, text, int(count), f"{agreement:.6f}", f"{asked:.6f}", f"{loss:.5g}", f"{allowed:.5g}",
                   int(part["clear_misses"]), f"{part['cost'] / count:+.2g}", "holds" if agreement >= asked and loss <= allowed else "no")


def main(*folders):
    out, long = csv.writer(sys.stdout, lineterminator="\n"), folders[0] == "--far"
    out.writerow(FAR_HEAD if long else HEAD)
    for folder in map(Path, folders[long:]):
        lines = far(read(folder / "far.csv")) if long else judged(read(folder / "losses.csv"), read(folder / "recall.csv"))
        out.writerows((folder.name, *line) for line in lines)


if __name__ == "__main__":
    main(*sys.argv[1:])
