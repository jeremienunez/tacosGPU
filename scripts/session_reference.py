#!/usr/bin/env python3
"""Write, or check, the scores that another engine gives for 12 tokens of the pinned model.

BitGPU keeps, for the file of the pinned model, the scores of 12 tokens after its 28
blocks: one score per token of the vocabulary, from a NumPy script that shares no code
with this engine nor with llama.cpp. This script reads two of its files and records, for
each of the 12 tokens, its five highest scores with the tokens that they name, the size
of the row of its scores, and one score in 1,024. Nothing is computed here but that size
and that order: the values are those of the files. The Rust test S08 compares, on the
pinned file. See docs/SESSION.md.

    session_reference.py --from <folder> --write <file.tsv>
    session_reference.py --from <folder> --check <file.tsv>

<folder> is the folder of BitGPU that block_reference.py names, at the same revision.
The two files are refused unless they have the lengths that the pinned configuration
gives and the SHA-256 written below. Needs Python 3.9 and nothing else.
"""
import argparse
import hashlib
import heapq
import math
import struct
import sys
from pathlib import Path

import block_reference
import model_weights
from model_memory import read_lines
from operator_float32 import bits
from operator_oracle import field

SOURCE, CONFIGURATION, TOKENS = block_reference.SOURCE, block_reference.CONFIGURATION, block_reference.TOKENS
# The tokens, and the scores of each: one 32-bit float per token of the vocabulary.
IDS, SCORES = block_reference.IDS, "logits.bin"
SHA256 = {
    IDS: block_reference.SHA256[IDS],
    SCORES: "e01842bb5f4f76f9ed12b428470233a469d499bc4d87cac1dadb1ef48be6fec7",
}
# How many of the highest scores are recorded with their tokens, and one score in how many.
HIGHEST, PROBE_STEP = 5, 1024
# The order of the highest scores is recorded only if it is decided: no two neighbours
# among the HIGHEST + 1 highest scores of a token may be closer than this. It is a power
# of two, so that two 32-bit scores can be exactly that far apart: the test of this
# script holds that edge. The test S08 takes each score of the engine within 0.0002 of
# the recorded one, less than a quarter of it.
SMALLEST_GAP = 1 / 1024
HEADER = [
    "# The scores of the pinned model for 12 tokens, as another engine computes them.",
    "# Written by scripts/session_reference.py from files of BitGPU: do not edit by hand.",
    "# Lines and fields are described in fixtures/bonsai-1.7b/README.md.",
]


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"session_reference.py: {message}")


def read_file(folder, name, length, sha256):
    """The bytes of one file: of the length that is given, and with the SHA-256 that is
    pinned. No more than that length is read, plus one byte."""
    path = folder / name
    require(path.is_file(), f"{path}: no such file")
    with path.open("rb") as stream:
        content = stream.read(length + 1)
    require(len(content) == length, f"{path}: not {length} bytes")
    found = hashlib.sha256(content).hexdigest()
    require(found == sha256, f"{path}: SHA-256 {found}, not {sha256}")
    return content


def highest(place, row):
    """The tokens of the HIGHEST highest scores, the highest first. Refused when two
    neighbours among the HIGHEST + 1 highest are closer than SMALLEST_GAP."""
    order = heapq.nlargest(HIGHEST + 1, range(len(row)), key=row.__getitem__)
    for first, second in zip(order, order[1:]):
        require(row[first] - row[second] >= SMALLEST_GAP,
                f"token {place}: the scores of tokens {first} and {second}, among its {HIGHEST + 1} highest, "
                f"are closer than 1/{round(1 / SMALLEST_GAP)}")
    return order[:HIGHEST]


def lines(folder, pinned=None):
    """The lines of the record, from the two files of `folder`. `pinned` gives the
    SHA-256 of each file; the tests give those of files that they write."""
    pinned = SHA256 if pinned is None else pinned
    figures = dict(pair.split("=") for pair in model_weights.stated(read_lines(CONFIGURATION), "figures"))
    vocabulary = int(figures["vocabulary"])
    require(vocabulary > HIGHEST, f"a vocabulary of {vocabulary} tokens has no {HIGHEST + 1} highest scores")
    lengths = {IDS: 4 * TOKENS, SCORES: 4 * TOKENS * vocabulary}
    data = {name: read_file(folder, name, lengths[name], pinned[name]) for name in (IDS, SCORES)}
    tokens = struct.unpack(f"<{TOKENS}i", data[IDS])
    require(all(0 <= token < vocabulary for token in tokens), f"a token is not in a vocabulary of {vocabulary}")
    out = ["source\t" + "\t".join(SOURCE)]
    out += [f"file\t{name}\tbytes={lengths[name]}\tsha256:{pinned[name]}" for name in (IDS, SCORES)]
    out.append(f"text\ttokens={','.join(map(str, tokens))}\tpositions={','.join(map(str, range(TOKENS)))}")
    for place, token in enumerate(tokens):
        row = struct.unpack_from(f"<{vocabulary}f", data[SCORES], 4 * vocabulary * place)
        require(all(map(math.isfinite, row)), f"token {place}: a score is infinite or not a number")
        top = ",".join(f"{named}:{bits(row[named]):08x}" for named in highest(place, row))
        size = math.sqrt(math.fsum(x * x for x in row))
        out.append(f"scores\ttoken={token}\tposition={place}\tsize={bits(size):08x}\ttop={top}"
                   f"\tevery={PROBE_STEP}\t{field(row[::PROBE_STEP])}")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--from", dest="folder", type=Path, required=True)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    # Read before anything else: a file that cannot be a record is refused at once.
    recorded = read_lines(arguments.check) if arguments.check else None
    fresh = lines(arguments.folder)
    if arguments.write:
        arguments.write.write_text("\n".join(HEADER + fresh) + "\n", encoding="utf-8")
        print(f"Scores of the pinned model, from {SOURCE[0]}: {len(fresh)} lines written.")
    else:
        found = model_weights.problem(fresh, recorded)
        require(found is None, f"{arguments.check}: {found}")
        print(f"Scores of the pinned model, from {SOURCE[0]}: {len(fresh)} lines identical.")


if __name__ == "__main__":
    main()
