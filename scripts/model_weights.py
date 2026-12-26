#!/usr/bin/env python3
"""Write, or check, what the views of the weights of the small model must hold.

The small model has no file in the repository. Its manifest goes through
model_configuration.py first, which refuses what the engine would refuse; from the
lines that it gives, weights_file.py writes a file with one seed per tensor. This script
reads that file back with the independent reader of oracle_gguf.py, decodes every weight
and every gain, and records what the views of the engine must give. The decoding and the
normalization are those of the mirrors of the earlier slices, each result held against
exact arithmetic. No Rust code is used. The Rust tests V01 and V02 build the same file
and compare. See docs/WEIGHTS.md.

    model_weights.py --write <file.tsv>
    model_weights.py --check <file.tsv>

Every value is held as a Python number: a model of more than MAX_ORACLE_VALUES values,
as the pinned one, is refused before a weight is drawn. Needs Python 3.9 and nothing else.
"""
import argparse
import math
import struct
from pathlib import Path

import model_configuration
import operator_exact
import operator_mirror
import position_exact_rotary as rotary_exact
import position_mirror
from model_memory import read_lines
from operator_float32 import bits, fingerprint, from_bits
from operator_oracle import difference
from oracle_gguf import fnv1a64, read_gguf
from weights_file import build, described, drawn, require, source

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
HEADER = [
    "# What the views of the weights of the small model must hold: sizes and fingerprints.",
    "# Written by scripts/model_weights.py from {}: do not edit by hand.",
    "# Lines and fields are described in fixtures/weights/README.md.",
]
BLOCK_BYTES, BLOCK_WEIGHTS = 18, 128
# The inputs of the normalizations are drawn between -1 and 1, one seed per gain.
NORM_SEED_STEP = 0x85EBCA6B
NORM_LOW, NORM_HIGH = "bf800000", "3f800000"
# Every value of the model is held here as a Python number: a model of more is refused.
MAX_ORACLE_VALUES = 2_000_000


def payloads(data, tensors):
    """The payload of each tensor, in the order of the table. Every payload is looked for
    before any value is read; then every scale and every gain must be a finite number."""
    ranges = read_gguf(data)[3]
    for name, _, _ in tensors:
        start, size = ranges[name]
        require(start + size <= len(data), f"{name}: the file ends before its payload")
    found = [data[start:start + size] for start, size in (ranges[name] for name, _, _ in tensors)]
    for (name, storage, sizes), payload in zip(tensors, found):
        if storage == "F32":
            finite = all(math.isfinite(gain) for gain in struct.unpack(f"<{sizes[0]}f", payload))
        else:
            # The exponent of a scale is in the high byte of its two: all ones is no number.
            finite = all(high & 0x7C != 0x7C for high in payload[1::BLOCK_BYTES])
        what = "gain" if storage == "F32" else "scale"
        require(finite, f"{name}: a {what} is infinite or not a number")
    return found


def check_table(name, count, payload, weights):
    """Each weight is the scale of its block or its opposite, as its bit says: the word
    itself. The scale is read from its bits, not as the mirror reads it."""
    require(len(weights) == count, f"{name}: {len(weights)} weights decoded, not {count}")
    for start in range(0, len(payload), BLOCK_BYTES):
        block = payload[start:start + BLOCK_BYTES]
        scale = rotary_exact.scale_of(block)
        words = (bits(-scale), bits(scale))
        first = start // BLOCK_BYTES * BLOCK_WEIGHTS
        for index, weight in enumerate(weights[first:first + BLOCK_WEIGHTS]):
            require(bits(weight) == words[block[2 + index // 8] >> (index % 8) & 1],
                    f"{name}: weight {first + index} is not the scale of its block, as its bit says")


def views(data, tensors):
    """What each tensor holds, in the order of the table: its name, the rows and columns
    of a table, then the weights of a table row after row or the values of a gain."""
    held = []
    for (name, storage, sizes), payload in zip(tensors, payloads(data, tensors)):
        if storage == "F32":
            held.append((name, None, list(struct.unpack(f"<{sizes[0]}f", payload)), payload))
            continue
        cols, rows = sizes
        weights = position_mirror.embedding(rows, payload, list(range(rows)))
        check_table(name, rows * cols, payload, weights)
        held.append((name, (rows, cols), weights, payload))
    return held


def view_lines(held):
    """The sizes and the fingerprint of each view. No two views hold the same values: a
    view of the wrong tensor would be seen."""
    out = []
    for name, shape, values, _ in held:
        sizes = f"{len(values)}" if shape is None else f"{shape[0]}\t{shape[1]}"
        out.append(f"{'gains' if shape is None else 'table'}\t{name}\t{sizes}\tfnv:{fingerprint(values):016x}")
    require(len({line.rsplit("\t", 1)[1] for line in out}) == len(out), "two tensors hold the same values")
    return out


def stated(record, kind):
    """The fields of the one line of this kind, after the kind."""
    (line,) = [line for line in record if line.split("\t")[0] == kind]
    return line.split("\t")[1:]


def operator_lines(held, record):
    """The views in the operators that read them: a lookup of tokens through the first
    table, then a normalization with each gain, on as many values as a block gives it."""
    name, (rows, cols), _, payload = held[0]
    tokens = [rows - 1, 0, rows // 2, rows // 2]
    looked = position_mirror.embedding(rows, payload, tokens)
    rotary_exact.check_embedding(rows, cols, payload, tokens, looked)
    out = [f"lookup\t{name}\t{','.join(map(str, tokens))}\tfnv:{fingerprint(looked):016x}"]
    epsilon = from_bits(int(stated(record, "epsilon")[0], 16))
    attention = dict(field.split("=") for field in stated(record, "attention"))
    lengths = {"attn_q_norm.weight": int(attention["queries"]),
               "attn_k_norm.weight": int(attention["keys"])}
    gains = [(name, values) for name, shape, values, _ in held if shape is None]
    for place, (name, gain) in enumerate(gains):
        count = lengths.get(name.split(".", 2)[-1], len(gain))
        seed = NORM_SEED_STEP * (place + 1) & 0xFFFFFFFF
        field = f"draw:{count}:{seed:08x}:{NORM_LOW}:{NORM_HIGH}"
        values = drawn(field)
        result = operator_mirror.rms_norm(values, gain, epsilon)
        operator_exact.check_rms_norm(values, gain, epsilon, result)
        out.append(f"norm\t{name}\t{field}\tfnv:{fingerprint(result):016x}")
    return out


def small_model(manifest):
    """The record of the configuration of a small model, its tensors, how each payload is
    drawn, the bytes of its file and what each view holds."""
    # The manifest is opened once, by the script of the configuration, which refuses it
    # first: the file and what its views must give come from that one reading.
    record = model_configuration.lines(manifest)
    pairs, tensors = described(record)
    total_values = sum(
        math.prod(sizes) for _, _, sizes in tensors
    )
    require(
        total_values <= MAX_ORACLE_VALUES,
        f"model exceeds oracle limit of {MAX_ORACLE_VALUES} values",
    )
    sources = [source(place, storage, sizes) for place, (_, storage, sizes) in enumerate(tensors)]
    data = build(pairs, tensors, sources)
    return record, tensors, sources, data, views(data, tensors)


def lines(manifest):
    record, tensors, sources, data, held = small_model(manifest)
    out = [f"file\tbytes={len(data)}\tfnv:{fnv1a64(data):016x}"]
    out += [f"payload\t{name}\t{field}" for (name, _, _), field in zip(tensors, sources)]
    out += view_lines(held) + operator_lines(held, record)
    tables = [payload for _, shape, _, payload in held if shape is not None]
    blocks = sum(len(payload) for payload in tables) // BLOCK_BYTES
    out.append(f"census\ttables={len(tables)}\tgains={len(held) - len(tables)}"
               f"\tbytes={sum(len(payload) for _, _, _, payload in held)}\tblocks={blocks}")
    return out


def problem(fresh, recorded):
    """What a record says otherwise than the computed lines, or None. Its comments are
    not compared."""
    return difference(fresh, [line for line in recorded if not line.startswith("#")])


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    parser.add_argument("--manifest", type=Path,
                        default=FIXTURES / "configuration" / "small_manifest.tsv")
    arguments = parser.parse_args()
    # Read before computing: a file that cannot be a record is refused at once.
    recorded = read_lines(arguments.check) if arguments.check else None
    fresh = lines(arguments.manifest)
    if arguments.write:
        header = "\n".join(HEADER).format(arguments.manifest.name)
        arguments.write.write_text("\n".join([header] + fresh) + "\n", encoding="utf-8")
        print(f"Weights of the small model written: {len(fresh)} lines.")
    else:
        found = problem(fresh, recorded)
        require(found is None, f"{arguments.check}: {found}")
        print(f"Weights of the small model reproduced: {len(fresh)} lines identical.")


if __name__ == "__main__":
    main()
