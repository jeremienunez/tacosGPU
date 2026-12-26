#!/usr/bin/env python3
"""Write, or check, what another engine gives after the first block of the pinned model.

BitGPU keeps, for the file of the pinned model, the state of 12 tokens at several places
of its reference computation: a NumPy script that shares no code with this engine nor
with llama.cpp. This script reads three of its files and records the tokens, a
fingerprint of the row of each token in the table of tokens, and, for the state of each
token after the first block, one value in 32 and the size of the row. Nothing is computed
here: the values are those of the files. The Rust test B07 compares, on the pinned file.
See docs/BLOCK.md.

    block_reference.py --from <folder> --write <file.tsv>
    block_reference.py --from <folder> --check <file.tsv>

<folder> is the folder SOURCE[2] of the repository SOURCE[0] at the revision SOURCE[1].
The three files are refused unless they have the lengths that the pinned configuration
gives and the SHA-256 written below. Needs Python 3.9 and nothing else.
"""
import argparse
import hashlib
import math
import struct
import sys
from pathlib import Path

import model_weights
from model_memory import read_lines
from operator_float32 import bits, fingerprint, to_f32
from operator_oracle import field

CONFIGURATION = model_weights.FIXTURES / "bonsai-1.7b" / "configuration.tsv"
# Where the files come from: the repository, the revision and the folder. MIT licence.
SOURCE = ("stfurkan/bitgpu", "fb2d6c00a9a6800a1d92722b87af03007c59ab10", "test-fixtures/forward-1.7b-gguf")
# The tokens, their rows in the table of tokens, their states after the first block.
IDS, LOOKUP, STATES = "ids.i32.bin", "embed.bin", "layer0.bin"
SHA256 = {
    IDS: "e0cba9f99c6eb7ea1fad3dceef0461f220363f3807776a4fca241a004e31a901",
    LOOKUP: "7039a8b3108189e81cfd9a56508e304ce1490586df96e343b789a3cd0cee1378",
    STATES: "5729723336751d8eecbebe5728f2c0291c5ebb7ec0ef1525ecef794b5622dd33",
}
# How many tokens the files hold, and one value in how many is recorded.
TOKENS, PROBE_STEP = 12, 32
HEADER = [
    "# The first block of the pinned model on 12 tokens, as another engine computes it.",
    "# Written by scripts/block_reference.py from files of BitGPU: do not edit by hand.",
    "# Lines and fields are described in fixtures/bonsai-1.7b/README.md.",
]


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"block_reference.py: {message}")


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


def lines(folder, pinned=None):
    """The lines of the record, from the three files of `folder`. `pinned` gives the
    SHA-256 of each file; the tests give those of files that they write."""
    pinned = SHA256 if pinned is None else pinned
    figures = dict(pair.split("=") for pair in model_weights.stated(read_lines(CONFIGURATION), "figures"))
    width, vocabulary = int(figures["embedding"]), int(figures["vocabulary"])
    lengths = {IDS: 4 * TOKENS, LOOKUP: 4 * TOKENS * width, STATES: 4 * TOKENS * width}
    data = {name: read_file(folder, name, lengths[name], pinned[name]) for name in (IDS, LOOKUP, STATES)}
    tokens = struct.unpack(f"<{TOKENS}i", data[IDS])
    require(all(0 <= token < vocabulary for token in tokens), f"a token is not in a vocabulary of {vocabulary}")
    out = ["source\t" + "\t".join(SOURCE)]
    out += [f"file\t{name}\tbytes={lengths[name]}\tsha256:{pinned[name]}" for name in (IDS, LOOKUP, STATES)]
    out.append(f"text\ttokens={','.join(map(str, tokens))}\tpositions={','.join(map(str, range(TOKENS)))}")
    for place, token in enumerate(tokens):
        lookup, state = (struct.unpack_from(f"<{width}f", data[name], 4 * width * place) for name in (LOOKUP, STATES))
        require(all(map(math.isfinite, lookup + state)), f"token {place}: a value is infinite or not a number")
        size = to_f32(math.sqrt(math.fsum(x * x for x in state)))
        out.append(f"row\ttoken={token}\tposition={place}\tlookup=fnv:{fingerprint(lookup):016x}"
                   f"\tsize={bits(size):08x}\t{field(state[::PROBE_STEP])}")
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
        print(f"First block of the pinned model, from {SOURCE[0]}: {len(fresh)} lines written.")
    else:
        found = model_weights.problem(fresh, recorded)
        require(found is None, f"{arguments.check}: {found}")
        print(f"First block of the pinned model, from {SOURCE[0]}: {len(fresh)} lines identical.")


if __name__ == "__main__":
    main()
