#!/usr/bin/env python3
"""Write, or check, the expected results of the grouped-query attention.

The attention is written a second time in attention_mirror.py, from its definition in
docs/ATTENTION.md and without any Rust code. This script runs that second writing on
the values of attention_cases.py, checks every result against exact arithmetic
(attention_exact.py), and writes the 32-bit words that the Rust tests must find. The
chain of a model block also uses the second writings of the two earlier oracles, each
with its own exact check.

    attention_oracle.py --write <file.tsv>
    attention_oracle.py --check <file.tsv>

Needs Python 3.9 and nothing else. The lines are described in fixtures/attention/README.md.
"""
import argparse
import sys
from pathlib import Path

import attention_cases as cases
import attention_exact as exact
import attention_mirror as mirror
import operator_exact
import operator_mirror
import position_exact_rotary as rotary_exact
import position_mirror
from operator_oracle import LONGEST_FILE, difference, field, note, values_of, word
from position_oracle import plan_fields, words

HEADER = [
    "# Expected results of the grouped-query attention, as 32-bit words. Tab-separated.",
    "# Written by scripts/attention_oracle.py: do not edit by hand.",
    "# Lines and fields are described in fixtures/attention/README.md.",
]


def checked_plan(heads, kv_heads, head, measured):
    """The plan of the mirror, once the exact check of its scale has passed."""
    shape = mirror.plan(heads, kv_heads, head)
    note(measured, "scale", exact.check_scale(shape))
    return shape


def note_attention(measured, score, softmax, mix=None):
    note(measured, "score", score)
    note(measured, "softmax", softmax)
    note(measured, "mix", mix)


def scale_lines(measured):
    return [f"scale\t{head}\t{word(checked_plan(1, 1, head, measured).scale)}" for head in cases.HEADS]


def shares_lines(measured):
    lines = []
    for name, heads, kv_heads, head, index, queries, keys in cases.SHARES:
        shape = checked_plan(heads, kv_heads, head, measured)
        q, k = values_of(queries), values_of(keys)
        result = mirror.shares(shape, index, q, k)
        note_attention(measured, *exact.check_shares(shape, index, q, k, result))
        lines.append(f"shares\t{name}\t{heads}\t{kv_heads}\t{head}\t{index}\t{field(queries)}\t{field(keys)}"
                     f"\t{words(result)}")
    return lines


def attend_lines(measured):
    lines = []
    for name, heads, kv_heads, head, queries, keys, values in cases.ATTEND:
        shape = checked_plan(heads, kv_heads, head, measured)
        q, k, v = values_of(queries), values_of(keys), values_of(values)
        result = mirror.attend(shape, q, k, v)
        note_attention(measured, *exact.check_attend(shape, q, k, v, result))
        lines.append(f"attend\t{name}\t{heads}\t{kv_heads}\t{head}\t{field(queries)}\t{field(keys)}"
                     f"\t{field(values)}\t{words(result)}")
    return lines


def normalized(rows, gain, epsilon, measured):
    """Rows divided head by head by the root of their mean square, times a gain."""
    result = operator_mirror.rms_norm(rows, gain, epsilon)
    note(measured, "rms_norm", operator_exact.check_rms_norm(rows, gain, epsilon, result))
    return result


def rotated(rows, plan, power, slower, position, measured):
    """Rows of one token turned by the table of its position."""
    entries = position_mirror.table(plan, position)
    rotary_exact.check_table(plan, position, position_mirror.angles(plan, position), entries, power, slower)
    result = position_mirror.rotate(rows, entries)
    note(measured, "rotate", rotary_exact.check_rotate(rows, entries, result))
    return result


def chain_lines(measured):
    """A model block before its attention: queries and keys are normalized head by
    head, then turned by the position of their token; the values are used as they are."""
    lines = []
    for name, heads, kv_heads, positions, first, epsilon, query_gain, key_gain, queries, keys, values in cases.CHAIN:
        head, base, scaling = positions
        shape = checked_plan(heads, kv_heads, head, measured)
        plan = position_mirror.plan(head, base, scaling)
        _, _, power, slower = rotary_exact.check_plan(head, base, scaling, plan)
        width = kv_heads * head
        k = normalized(values_of(keys), values_of(key_gain), epsilon, measured)
        tokens = len(k) // width
        k = [value for token in range(tokens)
             for value in rotated(k[token * width:(token + 1) * width], plan, power, slower, first + token, measured)]
        q = normalized(values_of(queries), values_of(query_gain), epsilon, measured)
        q = rotated(q, plan, power, slower, first + tokens - 1, measured)
        v = values_of(values)
        result = mirror.attend(shape, q, k, v)
        note_attention(measured, *exact.check_attend(shape, q, k, v, result))
        lines.append(f"chain\t{name}\t{heads}\t{kv_heads}\t{plan_fields(head, base, scaling)}\t{first}"
                     f"\t{word(epsilon)}\t{field(query_gain)}\t{field(key_gain)}\t{field(queries)}"
                     f"\t{field(keys)}\t{field(values)}\t{words(result)}")
    return lines


def build():
    """The lines of the fixture and what was measured on the way."""
    measured = {}
    lines = list(HEADER)
    lines += scale_lines(measured)
    lines += shares_lines(measured)
    lines += attend_lines(measured)
    lines += chain_lines(measured)
    return lines, measured


def read_bounded(path):
    with path.open("rb") as stream:
        content = stream.read(LONGEST_FILE + 1)
    if len(content) > LONGEST_FILE:
        sys.exit(f"attention_oracle.py: {path}: longer than {LONGEST_FILE} bytes")
    return content.decode("utf-8")


def summary(lines, measured):
    """Distances are in steps for the scale, in shares of an allowance for the others."""
    parts = [f"{name} {float(value):.3f}" for name, value in sorted(measured.items())]
    return f"{len(lines) - len(HEADER)} lines. Largest distances: {', '.join(parts)}."


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    # Read before computing: a file that cannot be one of them is refused at once.
    recorded = read_bounded(arguments.check).splitlines() if arguments.check else None
    lines, measured = build()
    if arguments.write:
        arguments.write.write_text("\n".join(lines) + "\n", encoding="utf-8")
    else:
        problem = difference(lines, recorded)
        if problem:
            sys.exit(f"attention_oracle.py: {arguments.check}: {problem}")
    verb = "wrote" if arguments.write else "matches"
    print(f"Attention oracle: {verb} {summary(lines, measured)}")


if __name__ == "__main__":
    main()
