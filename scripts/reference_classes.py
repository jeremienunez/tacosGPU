#!/usr/bin/env python3
"""Write, or check, the classes of characters that the tokenizer reads.

The reference runtime, llama.cpp, cuts a text into pieces by looking at each character:
a letter, a number, a white space, or none of these. It holds these classes in a table
of its source. This script reads that table and records the letters, the numbers and
the white spaces as runs of code points. Nothing is computed here: the classes are those
of the file. See docs/TOKENIZER.md.

    reference_classes.py --from <source of llama.cpp> --write <file.tsv>
    reference_classes.py --from <source of llama.cpp> --check <file.tsv>

The source is the one that fetch_reference_runtime.sh fetches. The file that is read is
refused unless it has the length and the SHA-256 written below. Needs Python 3.9 and
nothing else.
"""
import argparse
import re
from pathlib import Path

from reference_record import read_lines, read_pinned, settle, stop

SCRIPT = "reference_classes.py"
# Where the table comes from: the repository, the revision and the file. MIT licence.
SOURCE = ("ggml-org/llama.cpp", "868803eb50d0c014f8c68a6ab94a877e90920416", "src/unicode-data.cpp")
LENGTH = 312_975
SHA256 = "f1454f9361a1a0abb85b3f20a8536cd60b2b6732c0de9ea589efd74a219b82e5"
# One entry of the table: the first code point of a run, then its flags.
ENTRY = re.compile(r"\{0x([0-9A-F]{6}), 0x([0-9A-F]{4})\},")
SPACE = re.compile(r"0x([0-9A-F]{6}),")
# The low byte of the flags holds one category; two of them are read.
CATEGORIES, NUMBER, LETTER = 0x00FF, 0x0002, 0x0004
CODE_POINTS = 0x110000
HEADER = [
    "# The classes of characters that the tokenizer reads: letters, numbers, white spaces.",
    "# Written by scripts/reference_classes.py from the source of llama.cpp: do not edit by hand.",
    "# Lines and fields are described in fixtures/tokenizer/README.md.",
]


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def body(text, name):
    """The lines between `<name> = {` and the next `};`."""
    opening = f"{name} = {{"
    require(text.count(opening) == 1, f"no single table {name}")
    start = text.index(opening)
    require("};" in text[start:], f"table {name} is not closed")
    return text[text.index("\n", start) + 1:text.index("};", start)].splitlines()


def table(text):
    """The class of every code point: `letter`, `number` or None, as the table of runs
    gives it. Every line must be an entry, the runs must follow each other from 0 to the
    end of the code points, and each must have one category."""
    entries = []
    for line in body(text, "unicode_ranges_flags"):
        found = ENTRY.fullmatch(line)
        require(found is not None, f"not an entry of the table: {line!r}")
        entries.append((int(found.group(1), 16), int(found.group(2), 16)))
    starts = [start for start, _ in entries]
    require(len(entries) > 1 and starts[0] == 0 and entries[-1] == (CODE_POINTS, 0),
            "the table does not go from 0 to the end of the code points")
    require(all(low < high for low, high in zip(starts, starts[1:])), "the runs are not in order")
    classes = []
    for (start, flags), end in zip(entries, starts[1:]):
        category = flags & CATEGORIES
        require(category != 0 and category & (category - 1) == 0,
                f"the run at {start:04X} has not one category")
        classes += [{LETTER: "letter", NUMBER: "number"}.get(category)] * (end - start)
    return classes


def spaces(text):
    """The code points of the set of white spaces, each once."""
    found = []
    for line in body(text, "unicode_set_whitespace"):
        entry = SPACE.fullmatch(line)
        require(entry is not None, f"not a white space of the set: {line!r}")
        found.append(int(entry.group(1), 16))
    require(found and all(low < high for low, high in zip(found, found[1:])) and found[-1] < CODE_POINTS,
            "the white spaces are not code points in order")
    return found


def runs(members):
    """The code points for which `members` is true, as runs: first and last of each."""
    out, first = [], None
    for point, inside in enumerate(members + [False]):
        if inside and first is None:
            first = point
        elif not inside and first is not None:
            out.append((first, point - 1))
            first = None
    return out


def lines(source, pinned=None):
    """The lines of the record, from the source of the reference runtime. `pinned` gives
    the length and the SHA-256 of the file; the tests give those of a file they write."""
    length, sha256 = (LENGTH, SHA256) if pinned is None else pinned
    content = read_pinned(SCRIPT, source / SOURCE[2], length, sha256)
    try:
        text = content.decode("utf-8")
    except UnicodeDecodeError:
        stop(SCRIPT, f"{source / SOURCE[2]}: not a text file")
    classes, white = table(text), set(spaces(text))
    require(all(classes[point] is None for point in white), "a white space is a letter or a number")
    found = {
        "letter": runs([name == "letter" for name in classes]),
        "number": runs([name == "number" for name in classes]),
        "space": runs([point in white for point in range(CODE_POINTS)]),
    }
    out = ["source\t" + "\t".join(SOURCE) + f"\tbytes={length}\tsha256:{sha256}"]
    out += [f"count\t{name}\truns={len(found[name])}\tpoints={sum(last - first + 1 for first, last in found[name])}"
            for name in found]
    out += [f"{name}\t{first:04X}\t{last:04X}" for name in found for first, last in found[name]]
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--from", dest="source", type=Path, required=True)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    # Read before anything else: a file that cannot be a record is refused at once.
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    settle(SCRIPT, f"Classes of characters, from {SOURCE[0]}", HEADER, lines(arguments.source),
           arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
