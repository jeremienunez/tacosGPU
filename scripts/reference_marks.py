#!/usr/bin/env python3
"""Write, or check, the combining marks that the tokenizer of a hybrid file reads.

The reference runtime cuts the text of a hybrid file as it cuts the text of the pinned
model, but for one class of characters: a combining mark goes with the letters. Its
source holds the marks in the table of its letters and its numbers. This script reads
that table and records the marks as runs of code points; from that record it writes
the table of bytes in which the Rust code reads them. Nothing is computed here: the
marks are those of the file. See docs/TOKENIZER.md.

    reference_marks.py --from <source of llama.cpp> (--write | --check) <marks.tsv>
    reference_marks.py --table (--write | --check) [--record <marks.tsv>] [--folder <folder>]

The source is the one that reference_classes.py reads, with the same length and the
same SHA-256. The table holds four bytes for each run, the runs in order: a 32-bit
number, low byte first, which is the first code point of the run times 256, plus how
many code points follow the first one in the run. Needs Python 3.9 and nothing else.
"""
import argparse
import struct
from pathlib import Path

import reference_classes
from reference_record import read_bytes, read_lines, read_pinned, settle, stop

SCRIPT = "reference_marks.py"
ROOT = Path(__file__).resolve().parent.parent
RECORD = ROOT / "fixtures" / "hybrid" / "character_marks.tsv"
FOLDER = ROOT / "crates" / "tacosgpu-core" / "src" / "tokenizer"
TABLE = "mark_table.bin"
# The category of a combining mark, in the low byte of the flags of a run.
CATEGORIES, MARK = 0x00FF, 0x0010
CODE_POINTS = 0x110000
# What four bytes hold: a first code point in three bytes, a count in one.
FIRSTS, FOLLOWERS = 1 << 24, 1 << 8
HEADER = [
    "# The combining marks that the tokenizer of a hybrid file reads with the letters.",
    "# Written by scripts/reference_marks.py from the source of llama.cpp: do not edit by hand.",
    "# Lines and fields are described in fixtures/hybrid/README.md.",
]


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def marks(text):
    """Whether each code point is a mark, as the table of runs of the source gives it."""
    entries = []
    for line in reference_classes.body(text, "unicode_ranges_flags"):
        found = reference_classes.ENTRY.fullmatch(line)
        require(found is not None, f"not an entry of the table: {line!r}")
        entries.append((int(found.group(1), 16), int(found.group(2), 16)))
    starts = [start for start, _ in entries]
    require(entries and starts[0] == 0 and entries[-1] == (CODE_POINTS, 0),
            "the table does not go from 0 to the end of the code points")
    require(all(low < high for low, high in zip(starts, starts[1:])), "the runs are not in order")
    members = []
    for (start, flags), end in zip(entries, starts[1:]):
        category = flags & CATEGORIES
        require(category != 0 and category & (category - 1) == 0,
                f"the run at {start:04X} has not one category")
        members += [category == MARK] * (end - start)
    return members


def lines(source, pinned=None):
    """The lines of the record, from the source of the reference runtime."""
    name = reference_classes.SOURCE[2]
    length, sha256 = (reference_classes.LENGTH, reference_classes.SHA256) if pinned is None else pinned
    content = read_pinned(SCRIPT, source / name, length, sha256)
    try:
        text = content.decode("utf-8")
    except UnicodeDecodeError:
        stop(SCRIPT, f"{source / name}: not a text file")
    found = reference_classes.runs(marks(text))
    white = set(reference_classes.spaces(text))
    require(not any(first <= point <= last for point in white for first, last in found),
            "a white space is a mark")
    points = sum(last - first + 1 for first, last in found)
    return (["source\t" + "\t".join(reference_classes.SOURCE) + f"\tbytes={length}\tsha256:{sha256}",
             f"count\tmark\truns={len(found)}\tpoints={points}"]
            + [f"mark\t{first:04X}\t{last:04X}" for first, last in found])


def table(record):
    """The bytes of the table, from the lines of a record."""
    fields = [line.split("\t") for line in record]
    stated = [line for line in fields if line[:2] == ["count", "mark"]]
    found = []
    for line in fields:
        if line[0] != "mark":
            continue
        require(len(line) == 3, f"not a run of marks: {line}")
        try:
            first, last = int(line[1], 16), int(line[2], 16)
        except ValueError:
            stop(SCRIPT, f"not a run of marks: {line}")
        require(first <= last < min(CODE_POINTS, FIRSTS), f"not a run of code points: {line}")
        require(last - first < FOLLOWERS, f"a run too long for one byte: {line}")
        require(not found or found[-1][1] + 1 < first, f"a run is not after the one before: {line}")
        found.append((first, last))
    points = sum(last - first + 1 for first, last in found)
    require(len(stated) == 1 and stated[0][2:] == [f"runs={len(found)}", f"points={points}"],
            f"the record does not state {len(found)} runs and {points} code points")
    return b"".join(struct.pack("<I", first * FOLLOWERS + last - first) for first, last in found)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--from", dest="source", type=Path)
    parser.add_argument("--table", action="store_true")
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", nargs="?", const=RECORD, type=Path)
    action.add_argument("--check", nargs="?", const=RECORD, type=Path)
    parser.add_argument("--record", type=Path, default=RECORD)
    parser.add_argument("--folder", type=Path, default=FOLDER)
    arguments = parser.parse_args()
    require((arguments.source is None) == arguments.table, "give --from or --table, and not both")
    if arguments.table:
        fresh = table(read_lines(SCRIPT, arguments.record))
        path = arguments.folder / TABLE
        require(arguments.folder.is_dir(), f"{arguments.folder}: no such folder")
        if arguments.write is not None:
            path.write_bytes(fresh)
        else:
            require(read_bytes(SCRIPT, path, 2 * len(fresh)) == fresh, f"{path}: not the table of the record")
        done = "written" if arguments.write is not None else "identical"
        print(f"Table of the combining marks: {done}, {len(fresh)} bytes.")
        return
    # Read before anything else: a file that cannot be a record is refused at once.
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check is not None else None
    settle(SCRIPT, f"Combining marks, from {reference_classes.SOURCE[0]}", HEADER, lines(arguments.source),
           arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
