"""Gather what the runs wrote for one model into the two tables that the judge reads.

    python3 tables.py MODEL DATA OUT...
    python3 tables.py --far MODEL DATA OUT...

MODEL is the name of its file without `.gguf`. Every OUT is a folder of run.py. DATA/MODEL
receives losses.csv, the sums of each block of positions, and recall.csv: for each text and
each condition, how many numbers the reference finds, and how many of them are lost or gained.
With `--far` it receives far.csv, the sums of the long texts of the second stage.
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

from judge import FAR, REFERENCE

LOSSES = ("text", "condition", "start", "positions", "same", "clear_misses", "loss", "cost")
COUNTS = ("text", "condition", "known", "lost", "gained")


def counted(rows):
    """One line for each condition of a run on one text, against the reference of that run."""
    found = defaultdict(dict)
    for row in rows:
        found[row["condition"]][row["asked"]] = int(row["found"])
    known = found.pop(REFERENCE)
    for name, other in found.items():
        yield (rows[0]["text"], name, sum(known.values()), sum(known[key] and not other[key] for key in known),
               sum(other[key] and not known[key] for key in known))


def gathered(texts, folders):
    """The lines of both tables, in the order of `texts`. Every text must have been read."""
    texts, losses, recall, read = list(texts), [], [], set()
    for file in sorted(path for folder in folders for path in Path(folder).glob("*.csv")):
        with open(file, newline="") as table:
            rows = list(csv.DictReader(table))
        for name in {(row["text"], row["condition"]) for row in rows if row["condition"] != REFERENCE}:
            if name in read:
                raise ValueError(f"{', '.join(name)}: read twice")
            if name[0] not in texts:
                raise ValueError(f"{name[0]}: not a text of this stage")
            read.add(name)
        if "asked" in rows[0]:
            recall += counted(rows)
        else:
            losses += [tuple(row[name] for name in LOSSES) for row in rows]
    missing = [text for text in texts if text not in {name for name, _ in read}]
    if missing:
        raise ValueError(f"not read: {', '.join(missing)}")
    place = lambda line: texts.index(line[0])
    return sorted(losses, key=place), sorted(recall, key=place)


def of_the_stage(rows, long):
    """The texts of a stage: those that go past FAR, or the others."""
    return [row["text"] for row in rows if (int(row["tokens"]) > FAR) == long]


def main(*words):
    long = words[0] == "--far"
    model, data, *folders = words[long:]
    with open(Path(__file__).parent / "data" / "texts.csv", newline="") as file:
        texts = of_the_stage([row for row in csv.DictReader(file) if row["model"] == model], long)
    out = Path(data) / model
    out.mkdir(parents=True, exist_ok=True)
    for name, head, lines in zip(("far",) if long else ("losses", "recall"), (LOSSES, COUNTS), gathered(texts, folders)):
        with open(out / f"{name}.csv", "w", newline="") as file:
            table = csv.writer(file, lineterminator="\n")
            table.writerow(head)
            table.writerows(lines)


if __name__ == "__main__":
    main(*sys.argv[1:])
