#!/usr/bin/env python3
"""Record the bytes that each pinned hybrid model and a session of each context fix.

    hybrid_memory.py --contexts 512,1024,2048,4096,8192 (--write|--check)
                     fixtures/hybrid/memory.tsv

Reads only the key and tensor lines of fixtures/hybrid/configuration_<model>.tsv,
recomputes the lengths from the keys by its own arithmetic and the payload from the
tensor sizes, then writes or checks fixtures/hybrid/memory.tsv. Needs Python 3.9 and
nothing else.
"""
import argparse
import sys
from pathlib import Path

from hybrid_configuration import FLOATS, TERNARY, figures, lengths
from hybrid_directory import read_given

MODELS = ("2b", "4b", "9b", "27b")
F32_BYTES = 4
PTQ1_WEIGHTS = 128
PTQ1_BYTES = 28
SCALE_BYTES = 2
# The sums that the product through sums keeps for a block of 128 columns: one for each
# value of each of the 26 bytes of digits of a block.
SUMS = 26 * 256


def read_model(path):
    """The figures and the tensors of a configuration record, from its first part alone."""
    text = path.read_text(encoding="utf-8")
    given = [line for line in text.splitlines() if line.startswith(("key\t", "tensor\t"))]
    keys, tensors = read_given(given)
    return figures(keys), tensors


def payload(tensors):
    """The payload bytes of the tensors, less the scales, and the scales of the blocks."""
    weights = scales = 0
    for name, (storage, sizes) in tensors.items():
        if storage == FLOATS:
            values = 1
            for size in sizes:
                values *= size
            weights += values * F32_BYTES
        elif storage == TERNARY:
            if len(sizes) != 2:
                raise ValueError(f"{name}: a PTQ1_0 tensor needs two sizes")
            columns, rows = sizes
            blocks = rows * ((columns + PTQ1_WEIGHTS - 1) // PTQ1_WEIGHTS)
            weights += blocks * (PTQ1_BYTES - SCALE_BYTES)
            scales += blocks * SCALE_BYTES
        else:
            raise ValueError(f"{name}: unknown tensor type {storage}")
    return weights, scales


def header(contexts):
    """The comment lines and the contexts of a memory record."""
    return [
        "# What each pinned hybrid model and a session of each context fix, item by item.",
        "# Written by scripts/hybrid_memory.py: do not edit by hand.",
        "# The lines and their fields are described in fixtures/hybrid/README.md.",
        f"contexts\t{','.join(map(str, contexts))}",
    ]


def plan_lines(model, f, tensors, contexts):
    """One plan line for each context of one model."""
    weights, scales = payload(tensors)
    kinds = f["kinds"]
    recurrent_blocks = kinds.count("R")
    attention_blocks = kinds.count("A")
    convolution_each = (f["kernel"] - 1) * f["projected"]
    recurrent_each = f["value_heads"] * f["state"] * f["state"]
    widest = max(f["embedding"], f["feed_forward"], f["queries"], f["inner"])
    sums = (widest // PTQ1_WEIGHTS) * SUMS
    out = []
    for context in contexts:
        session, working = lengths(f, context)
        convolution = recurrent_blocks * convolution_each
        recurrent = recurrent_blocks * recurrent_each
        attention_cache = attention_blocks * 2 * f["keys"] * context
        if session != convolution + recurrent + attention_cache:
            raise ValueError(f"the lengths of context {context} do not split as counted")
        fields = [
            ("weights", weights),
            ("scales", scales),
            ("logits", f["vocabulary"] * F32_BYTES),
            ("attention_cache", attention_cache * F32_BYTES),
            ("convolution", convolution * F32_BYTES),
            ("recurrent", recurrent * F32_BYTES),
            ("working", (working + sums) * F32_BYTES),
        ]
        out.append("\t".join(
            ["plan", model, f"context={context}"] + [f"{name}={value}" for name, value in fields]
        ))
    return out


def build(directory, contexts):
    """The lines of the memory record of a directory of configuration records."""
    lines = header(contexts)
    for model in MODELS:
        path = directory / f"configuration_{model}.tsv"
        try:
            f, tensors = read_model(path)
            lines.extend(plan_lines(model, f, tensors, contexts))
        except (OSError, KeyError, ValueError) as why:
            raise SystemExit(f"hybrid_memory.py: {path}: {why}")
    return lines


def check(path, lines):
    """Zero when the file is the record, else one with the first differing line."""
    try:
        kept = path.read_text(encoding="utf-8").splitlines()
    except OSError as why:
        print(f"hybrid_memory.py: {path}: {why}", file=sys.stderr)
        return 1
    for number, (want, found) in enumerate(zip(lines, kept), 1):
        if want != found:
            print(f"hybrid_memory.py: {path}: line {number} differs", file=sys.stderr)
            print(f"  expected: {want}", file=sys.stderr)
            print(f"  found:    {found}", file=sys.stderr)
            return 1
    if len(lines) != len(kept):
        number = min(len(lines), len(kept)) + 1
        if len(lines) > len(kept):
            print(f"hybrid_memory.py: {path}: line {number} is missing: {lines[number - 1]}",
                  file=sys.stderr)
        else:
            print(f"hybrid_memory.py: {path}: line {number} is extra: {kept[number - 1]}",
                  file=sys.stderr)
        return 1
    print(f"hybrid_memory.py: {path} is up to date")
    return 0


def context_list(text):
    """The contexts of --contexts, distinct and positive, in the given order."""
    try:
        values = [int(part) for part in text.split(",")]
    except ValueError as why:
        raise argparse.ArgumentTypeError(f"not a list of contexts: {text}") from why
    if not values or any(value <= 0 for value in values) or len(set(values)) != len(values):
        raise argparse.ArgumentTypeError(f"not distinct positive contexts: {text}")
    return values


def arguments():
    """The options of the command."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--contexts", type=context_list, required=True, metavar="LIST")
    choice = parser.add_mutually_exclusive_group(required=True)
    choice.add_argument("--write", action="store_true")
    choice.add_argument("--check", action="store_true")
    parser.add_argument("record", type=Path)
    return parser.parse_args()


def main():
    """Write or check the memory record."""
    options = arguments()
    lines = build(options.record.parent, options.contexts)
    if options.write:
        options.record.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"hybrid_memory.py: {len(lines)} lines for {len(MODELS)} models")
    else:
        raise SystemExit(check(options.record, lines))


if __name__ == "__main__":
    main()
