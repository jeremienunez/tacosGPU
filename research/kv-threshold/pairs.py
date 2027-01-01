"""A condition read on each pair of texts: two texts of one kind make a pair.

    python3 pairs.py DATA/MODEL CONDITION [OTHER]

With OTHER, a pair speaks against CONDITION when it agrees less than OTHER or loses more.
Alone, when it misses a threshold of the judge. The last line counts these pairs: the leaves
M1, M3 and M8 of the tree of conjectures are refuted by two of the five.
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

from judge import AGREEMENT, LOSS, read

HEAD = ("pair", "positions", "agreement", "loss", "agreement_other", "loss_other", "against")


def kind(text):
    """Novels go by their language, the others by what they are."""
    first, second, *_ = text.split("-")
    return f"{first}-{second}" if first == "prose" else first


def means(rows, condition):
    """For each kind: the positions, the agreement and the loss of a condition."""
    found = defaultdict(lambda: [0.0, 0.0, 0.0])
    for row in rows:
        if row["condition"] == condition:
            for at, name in enumerate(("positions", "same", "loss")):
                found[kind(row["text"])][at] += float(row[name])
    if not found:
        raise ValueError(f"{condition}: not read")
    return {name: (int(count), same / count, loss / count) for name, (count, same, loss) in found.items()}


def refused(agreement, loss):
    return not (agreement >= AGREEMENT and loss <= LOSS)


def compared(rows, condition, other=None):
    """One line for each pair. The last field is 1 when the pair speaks against the condition."""
    beside = means(rows, other) if other else {}
    for name, (count, agreement, loss) in means(rows, condition).items():
        if not other:
            yield name, count, agreement, loss, "", "", int(refused(agreement, loss))
            continue
        same, kept = beside[name][1:]
        yield name, count, agreement, loss, same, kept, int(not (agreement >= same and loss <= kept))


def main(folder, *names):
    lines = list(compared(read(Path(folder) / "losses.csv"), *names))
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(HEAD)
    out.writerows((name, count, *(f"{value:.6g}" if value != "" else "" for value in values), against)
                  for name, count, *values, against in lines)
    print(f"{sum(line[-1] for line in lines)} of {len(lines)} pairs against {names[0]}")


if __name__ == "__main__":
    main(*sys.argv[1:])
