#!/usr/bin/env python3
"""Write, or check, where the reference runtime cuts fixed texts into pieces.

Before any merge, the reference runtime, llama.cpp at the pinned revision, cuts a
stretch of ordinary text into pieces. The program reference_pieces, built with it by
reference/CMakeLists.txt, gives the place after each piece. This script computes no
cut: it gives the texts to the program and keeps what it answers.

    reference_pieces.py <reference_pieces> --texts <texts.json> (--write | --check) <ends.tsv>

Needs Python 3.9 and nothing else. See docs/TOKENIZER.md.
"""
import argparse
import struct
import subprocess
from pathlib import Path

from reference_record import listed, read_lines, settle, stop

SCRIPT = "reference_pieces.py"
HEADER = [
    "# Where llama.cpp, at the pinned revision, cuts fixed texts into pieces, before any merge.",
    "# Written by scripts/reference_pieces.py: do not edit by hand.",
    "# Lines and fields are described in the README.md of this folder.",
]
# Longer than any run: the 133,481 texts of the campaign take a few seconds.
SECONDS = 300


def require(script, condition, message):
    if not condition:
        stop(script, message)


def packed(texts):
    """Texts as the program reads them: the length of each in bytes, then its bytes."""
    return b"".join(struct.pack("<I", len(text)) + text for text in texts)


def cut(script, program, texts):
    """What one run of the program answers for these texts, and the ends of the pieces
    of each. The answer must be the ends of these texts and nothing else: for each, as
    many ends as it counts, each after the one before, the last one the end of the text."""
    require(script, program.is_file(), f"{program}: no such program")
    try:
        done = subprocess.run([str(program)], input=packed(texts), capture_output=True, timeout=SECONDS, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        stop(script, f"the program did not run to its end: {error}")
    require(script, done.returncode == 0, f"the program failed with code {done.returncode}:\n"
            f"{done.stderr[-2000:].decode('utf-8', 'replace')}")
    answer = done.stdout
    require(script, len(answer) % 4 == 0, "the answer of the program is not whole numbers")
    numbers = struct.unpack(f"<{len(answer) // 4}I", answer)
    found, place = [], 0
    for which, text in enumerate(texts):
        require(script, place < len(numbers), f"the program gave no pieces for text {which}")
        ends = list(numbers[place + 1:place + 1 + numbers[place]])
        require(script, len(ends) == numbers[place], f"the answer stops inside the pieces of text {which}")
        ordered = all(before < after for before, after in zip([0] + ends, ends))
        require(script, ordered and (ends[-1] if ends else 0) == len(text),
                f"the pieces of text {which} do not follow each other to its end: {ends[:20]} for {len(text)} bytes")
        found.append(ends)
        place += 1 + len(ends)
    require(script, place == len(numbers), f"the program gave pieces for more than {len(texts)} texts")
    return answer, found


def lines_of(entries, ends):
    """One line for each text: its name, its bytes, how many pieces, and their ends."""
    lines = []
    for entry, found in zip(entries, ends):
        text = entry["text"].encode("utf-8")
        lines.append("\t".join(["pieces", entry["name"], text.hex() or "-", str(len(found)),
                                " ".join(map(str, found)) or "-"]))
    return lines


def texts_of(script, path):
    """The entries of a file of texts, each name once, and the bytes of each text."""
    entries = listed(script, path, "texts")
    names = [entry["name"] for entry in entries]
    twice = sorted({name for name in names if names.count(name) > 1})
    require(script, not twice, f"several texts have the same name: {', '.join(twice)}")
    try:
        return entries, [entry["text"].encode("utf-8") for entry in entries]
    except UnicodeEncodeError:
        stop(script, f"{path}: a text is not made of whole characters")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    parser.add_argument("--texts", type=Path, required=True)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    entries, texts = texts_of(SCRIPT, arguments.texts)
    _, ends = cut(SCRIPT, arguments.program, texts)
    fresh = [f"count\ttexts\t{len(entries)}"] + lines_of(entries, ends)
    settle(SCRIPT, "Reference pieces", HEADER, fresh, arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
