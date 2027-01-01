"""One model, one list of conditions, a few texts: what each condition changes.

    python3 run.py MODEL.gguf OUT LIST TEXT...

LIST is a list of conditions.py. A TEXT is a file that texts.py or recall.py wrote. For
each one OUT receives a table of its name: the sums of each BLOCK of positions, or one line
for each number to find again. Texts are independent: a run can stop between two of them.
"""
import csv
import sys
import time
from pathlib import Path

import cupy as cp
import numpy as np

import conditions
from dense import Dense
from hybrid import Hybrid
from measure import FIELDS, against, chosen
from recall import DIGITS
from texts import recognized
from weights import Weights

# A wrong choice counts as a clear one when the reference preferred its token by this share.
BLOCK, CLEAR = 512, 0.1
# The card also draws the screen: the study leaves it this much of its memory.
LEFT = 2 << 30
LOSSES = ("text", "condition", "start", "positions", "same", "clear_misses", "loss", "cost")
RECALL = ("text", "condition", "told", "asked", "digits", "found")


def blocks(values):
    """The sums of each block of positions. The cost is what the token that really follows
    costs more than with the reference: the last position of a text has none."""
    same, loss, lead, known, found = (values[:, n] for n in range(len(FIELDS)))
    for start in range(0, len(values), BLOCK):
        part = slice(start, start + BLOCK)
        yield (start, len(same[part]), int(same[part].sum()),
               int(((same[part] == 0) & (lead[part] >= CLEAR)).sum()),
               f"{loss[part].sum():.5g}", f"{np.nansum(found[part] - known[part]):.5g}")


def losses(model, ids, wanted):
    rows = model.last(ids, wanted)
    for condition, values in zip(wanted[1:], against(rows[0], rows[1:], ids, model.scorer())):
        for line in blocks(values[0]):
            yield condition.name, *line


def recall(model, held, wanted):
    ids, place = held["ids"][None], held["answers"][:, None] + np.arange(DIGITS)
    rows, scores = model.last(ids, wanted), model.scorer()
    for condition, row in zip(wanted, rows):
        right = chosen(row[0], place - 1, scores) == ids[0][place]
        for told, asked, digits in zip(held["told"], held["answers"], right):
            yield condition.name, told, asked, int(digits.sum()), int(digits.all())


def main(path, out, name, *texts):
    pool = cp.get_default_memory_pool()
    pool.set_limit(cp.cuda.Device().mem_info[1] - LEFT)
    weights, out = Weights(path), Path(out)
    model = (Dense if "qwen3.block_count" in weights.keys else Hybrid)(weights)
    wanted = (conditions.REFERENCE, *getattr(conditions, name))
    out.mkdir(parents=True, exist_ok=True)
    for file in map(Path, texts):
        clock, held = time.time(), np.load(file)
        recognized(Path(path).stem, file.stem, held if file.suffix == ".npy" else held["ids"])
        head, lines = (LOSSES, losses(model, held[None], wanted)) if file.suffix == ".npy" else \
            (RECALL, recall(model, held, wanted))
        lines = [(file.stem, *line) for line in lines]
        with open(out / f"{file.stem}.csv", "w", newline="") as table:
            table = csv.writer(table, lineterminator="\n")
            table.writerow(head)
            table.writerows(lines)
        print(file.stem, f"{time.time() - clock:.1f} s", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
