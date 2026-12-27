#!/usr/bin/env python3
"""Write, or check, the SHA-256 of fixed messages, as the library of Python gives it.

The engine recognises a chat template by its SHA-256, which it computes itself. This
script writes what `hashlib` gives for messages of every length from 0 to 200 bytes and
of a few longer ones, so that the test of the engine holds each place where a message
ends in a block. Nothing here imports the Rust code or reads its output.

    text_fingerprints.py (--write | --check) <fingerprints.tsv>

Needs Python 3.9 and nothing else. See docs/TEXT.md.
"""
import argparse
import hashlib
from pathlib import Path

from reference_record import read_lines, settle

SCRIPT = "text_fingerprints.py"
HEADER = [
    "# The SHA-256 of fixed messages, as hashlib of Python gives it.",
    "# Written by scripts/text_fingerprints.py: do not edit by hand.",
    "# Lines and fields are described in the README.md of this folder.",
]
# Every length up to three blocks and eight bytes, then the length of the pinned chat
# template and three longer messages, one of them a whole number of blocks.
LENGTHS = list(range(201)) + [1000, 4063, 65536, 100000]
RULE = "byte i of a message is (131 * i + 89) modulo 256"


def message(length):
    """The message of a length: the bytes that the rule states."""
    return bytes((131 * place + 89) % 256 for place in range(length))


def lines():
    return [f"rule\t{RULE}", f"count\tmessages\t{len(LENGTHS)}"] + [
        f"sha256\t{length}\t{hashlib.sha256(message(length)).hexdigest()}" for length in LENGTHS]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    settle(SCRIPT, "Fingerprints", HEADER, lines(), arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
