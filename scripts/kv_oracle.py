#!/usr/bin/env python3
"""Write, or check, what the formats of the KV cache must give.

    kv_oracle.py --write fixtures/kv
    kv_oracle.py --check fixtures/kv
    kv_oracle.py --check fixtures/kv --only pages.tsv

Needs Python 3.9 and nothing else. The lines are described in fixtures/kv/README.md.
"""
import argparse
import sys
from pathlib import Path

import kv_levels
import kv_paged
import kv_pages
import kv_sessions
import kv_sixteen_bits

HEADER = ["# Written by scripts/kv_oracle.py: do not edit by hand. See README.md."]
FILES = {
    "sixteen_bits.tsv": kv_sixteen_bits.lines,
    "dense_sixteen_bits.tsv": kv_sessions.dense,
    "hybrid_sixteen_bits.tsv": kv_sessions.hybrid,
    "levels.tsv": kv_levels.lines,
    "pages.tsv": kv_pages.lines,
    "paged_texts.tsv": kv_paged.lines,
}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    parser.add_argument("--only", choices=FILES, help="this file alone: paged_texts.tsv takes half a minute")
    asked = parser.parse_args()
    for name in [asked.only] if asked.only else FILES:
        lines = FILES[name]
        path = (asked.write or asked.check) / name
        text = "\n".join([*HEADER, *lines()]) + "\n"
        if asked.write:
            path.write_text(text, encoding="utf-8")
        elif path.read_text(encoding="utf-8") != text:
            sys.exit(f"kv_oracle.py: {path} is not what the script computes")
        print(f"KV oracle: {name}, {text.count(chr(10)) - len(HEADER)} lines.")


if __name__ == "__main__":
    main()
