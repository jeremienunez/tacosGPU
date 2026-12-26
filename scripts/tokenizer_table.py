#!/usr/bin/env python3
"""Write, or check, the two tables of the classes of characters that the Rust code reads.

The record of the classes holds runs of code points. The crate reads a class in a table
of bytes: two bits for each code point, and each run of code points that comes several
times is stored once. This script writes two tables that hold the same classes:

    character_table.bin        8,328 bytes, read in two steps
    character_table_tiny.bin   4,473 bytes, read in four steps

Both end with one byte for each of the first 256 code points. The Rust code knows where
each part of a table starts, so a record that gives parts of other lengths is refused.
See docs/TOKENIZER.md.

    tokenizer_table.py --write
    tokenizer_table.py --check

Both read fixtures/tokenizer/character_classes.tsv, once. --record and --folder name
another record and another folder for the tables: the tests use them. Needs Python 3.9
and nothing else.
"""
import argparse
from pathlib import Path

from reference_record import read_bytes, read_lines, stop

SCRIPT = "tokenizer_table.py"
ROOT = Path(__file__).resolve().parent.parent
RECORD = ROOT / "fixtures" / "tokenizer" / "character_classes.tsv"
FOLDER = ROOT / "crates" / "tacosgpu-core" / "src" / "tokenizer"
# The two bits of each class; a code point of no class has 0.
CODES = {"letter": 1, "number": 2, "space": 3}
CODE_POINTS = 0x110000
# The tables stop here: the record must class no code point from here on.
END = 0x32400
DIRECT = 256
# Each table, and the lengths of its parts that the Rust code counts on.
PARTS = {
    "character_table.bin": (1608, 6464, DIRECT),
    "character_table_tiny.bin": (201, 464, 3232, 320, DIRECT),
}


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def runs_of(record):
    """The runs of each class, held against the counts that the record states: in
    order, apart from each other, inside the code points."""
    fields = [line.split("\t") for line in record]
    require(all(line[0] in ("source", "count", *CODES) for line in fields), "a line of the record is of no known kind")
    counted = [line[1:] for line in fields if line[0] == "count"]
    require(all(len(line) == 3 for line in counted) and sorted(line[0] for line in counted) == sorted(CODES),
            "the record does not count each of the three classes once")
    counts = {line[0]: line[1:] for line in counted}
    found = {}
    for name in CODES:
        try:
            runs = [(int(first, 16), int(last, 16)) for _, first, last in
                    (line for line in fields if line[0] == name)]
        except ValueError:
            stop(SCRIPT, f"a run of the class {name} is not two code points")
        ordered = all(first <= last for first, last in runs) and all(
            before[1] + 1 < after[0] for before, after in zip(runs, runs[1:]))
        require(runs and ordered and runs[-1][1] < CODE_POINTS, f"the runs of the class {name} are not in order")
        points = sum(last - first + 1 for first, last in runs)
        require(counts[name] == [f"runs={len(runs)}", f"points={points}"],
                f"the class {name} has not the runs that the record counts")
        found[name] = runs
    return found


def classes_of(runs):
    """The two bits of every code point that the tables hold. A code point is of one
    class at most, and none is classed past the end of the tables."""
    classes = bytearray(END)
    for name, code in CODES.items():
        for first, last in runs[name]:
            require(last < END, f"the class {name} has a code point from U+{END:04X} on, where the tables stop")
            require(not any(classes[first:last + 1]), f"a code point of the class {name} has another class too")
            classes[first:last + 1] = bytes([code]) * (last - first + 1)
    return bytes(classes)


def shared(items, size):
    """Cut `items` in parts of `size` bytes and store each different part once: one
    byte for each part, the place of its content, then the contents."""
    kept = {}
    places = [kept.setdefault(items[start:start + size], len(kept)) for start in range(0, len(items), size)]
    require(len(kept) <= 256, f"{len(kept)} different parts of {size} bytes: a byte cannot name them")
    return bytes(places), b"".join(kept)


def tables(record):
    """The bytes of each table."""
    classes = classes_of(runs_of(record))
    # Four code points in a byte, the first one in its low bits.
    packed = bytes(sum(code << (2 * place) for place, code in enumerate(classes[start:start + 4]))
                   for start in range(0, END, 4))
    direct = classes[:DIRECT]
    # Standard: pages of 128 code points, each named by one byte.
    pages, patterns = shared(packed, 32)
    # Tiny: leaves of 8 code points; pages of 16 leaves; blocks of 8 pages.
    leaf_of, leaves = shared(packed, 2)
    page_of, leaf_pages = shared(leaf_of, 16)
    block_of, blocks = shared(page_of, 8)
    found = {"character_table.bin": (pages, patterns, direct),
             "character_table_tiny.bin": (block_of, blocks, leaf_pages, leaves, direct)}
    for file, parts in found.items():
        lengths = tuple(len(part) for part in parts)
        require(lengths == PARTS[file],
                f"{file}: parts of {lengths} bytes, and the Rust code reads parts of {PARTS[file]} bytes")
    return {file: b"".join(parts) for file, parts in found.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", action="store_true")
    action.add_argument("--check", action="store_true")
    parser.add_argument("--record", type=Path, default=RECORD)
    parser.add_argument("--folder", type=Path, default=FOLDER)
    arguments = parser.parse_args()
    fresh = tables(read_lines(SCRIPT, arguments.record))
    require(arguments.folder.is_dir(), f"{arguments.folder}: no such folder")
    for file, content in fresh.items():
        path = arguments.folder / file
        if arguments.write:
            path.write_bytes(content)
        else:
            require(read_bytes(SCRIPT, path, 2 * len(content)) == content, f"{path}: not the table of the record")
    done = "written" if arguments.write else "identical"
    sizes = " and ".join(f"{len(content)}" for content in fresh.values())
    print(f"Tables of the classes of characters: {len(fresh)} files {done}, {sizes} bytes.")


if __name__ == "__main__":
    main()
