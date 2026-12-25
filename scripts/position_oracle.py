#!/usr/bin/env python3
"""Write, or check, the expected results of the embedding lookup and the rotary positions.

The functions are written a second time in position_elementary.py and
position_mirror.py, from their definition in docs/POSITIONS.md and without any Rust
code. This script runs that second writing on the values of position_cases.py, checks
every result against exact arithmetic (position_exact.py, position_exact_rotary.py),
and writes the 32-bit words that the Rust tests must find.

    position_oracle.py --write <file.tsv>
    position_oracle.py --check <file.tsv>

Needs Python 3.9 and nothing else. The lines are described in fixtures/positions/README.md.
"""
import argparse
import sys
from pathlib import Path

import position_cases as cases
import position_elementary as elementary
import position_exact as exact
import position_exact_rotary as rotary_exact
import position_mirror as mirror
from operator_float32 import fingerprint
from operator_oracle import (LONGEST_FILE, difference, expected, field, note, single_lines,
                             sweep_line, values_of, word)

HEADER = [
    "# Expected results of the embedding lookup and the rotary positions, as 32-bit words.",
    "# Tab-separated. Written by scripts/position_oracle.py: do not edit by hand.",
    "# Lines and fields are described in fixtures/positions/README.md.",
]
# A table or a row of more values than this is recorded as a fingerprint.
WRITTEN_OUT = 16


def drawn_bytes(count, seed):
    """`count` bytes of a 1-bit table: xorshift32, one byte per step; the second byte of
    each block of 18 loses a bit, so that no scale is infinite or NaN."""
    state, payload = seed, bytearray()
    for index in range(count):
        state ^= (state << 13) & 0xFFFFFFFF
        state ^= state >> 17
        state ^= (state << 5) & 0xFFFFFFFF
        payload.append((state >> 8) & (0xBF if index % 18 == 1 else 0xFF))
    return bytes(payload)


def words(values):
    """Every word of a short result, a fingerprint of a long one."""
    return field(values) if len(values) <= WRITTEN_OUT else f"fnv:{fingerprint(values):016x}"


def scaling_field(scaling):
    return "none" if scaling is None else f"yarn:{word(scaling.factor)}:{scaling.original_context}"


def plan_fields(head, freq_base, scaling):
    return f"{head}\t{word(freq_base)}\t{scaling_field(scaling)}"


def checked_plan(head, freq_base, scaling, measured):
    """The plan of the mirror, once its exact check has passed."""
    plan = mirror.plan(head, freq_base, scaling)
    step, magnitude, power, slower = rotary_exact.check_plan(head, freq_base, scaling, plan)
    note(measured, "step between pairs", step)
    note(measured, "magnitude", magnitude)
    return plan, power, slower


def rotary_lines(measured):
    lines = []
    for name, head, freq_base, scaling, positions in cases.TABLES:
        plan, power, slower = checked_plan(head, freq_base, scaling, measured)
        for position in positions:
            entries = mirror.table(plan, position)
            entry, angle = rotary_exact.check_table(plan, position, mirror.angles(plan, position),
                                                    entries, power, slower)
            note(measured, "table", entry)
            note(measured, "angle", angle)
            lines.append(f"table\t{name}\t{plan_fields(head, freq_base, scaling)}\t{position}\t{words(entries)}")
            if name == "model" and position in cases.MODEL_PAIRS_AT:
                chosen = [entry for pair in cases.MODEL_PAIRS for entry in entries[2 * pair:2 * pair + 2]]
                lines.append(f"pairs\t{name}\t{plan_fields(head, freq_base, scaling)}\t{position}"
                             f"\t{','.join(map(str, cases.MODEL_PAIRS))}\t{field(chosen)}")
    for name, head, freq_base, scaling, position, values in cases.ROTATE:
        plan, _, _ = checked_plan(head, freq_base, scaling, measured)
        entries, before = mirror.table(plan, position), values_of(values)
        result = mirror.rotate(before, entries)
        note(measured, "rotate", rotary_exact.check_rotate(before, entries, result))
        lines.append(f"rotate\t{name}\t{plan_fields(head, freq_base, scaling)}\t{position}"
                     f"\t{field(values)}\t{expected((values,), result)}")
    for name, entries, values in cases.ROTATE_WITH:
        result = mirror.rotate(values, entries)
        note(measured, "rotate", rotary_exact.check_rotate(values, entries, result))
        lines.append(f"rotate_with\t{name}\t{field(entries)}\t{field(values)}\t{field(result)}")
    return lines


def embedding_lines():
    lines = []
    for name, rows, cols, table, tokens in cases.EMBEDDING:
        drawn = isinstance(table, cases.DrawnBytes)
        payload = drawn_bytes(*table) if drawn else table
        result = mirror.embedding(rows, payload, tokens)
        rotary_exact.check_embedding(rows, cols, payload, tokens, result)
        source = f"bytes:{table.count}:{table.seed:08x}" if drawn else f"hex:{payload.hex()}"
        lines.append(f"embedding\t{name}\t{rows}\t{cols}\t{source}\t{','.join(map(str, tokens))}"
                     f"\t{words(result)}")
    return lines


def build():
    """The lines of the fixture and what was measured on the way."""
    measured = {}
    lines = list(HEADER)
    lines += single_lines("ln", elementary.ln_f32, exact.check_ln, cases.LN_VALUES, measured)
    lines.append(sweep_line("ln", elementary.ln_f32, exact.check_ln, cases.LN_SWEEP, measured))
    for name, function, check in (("sin", elementary.sin_f32, exact.check_sin),
                                  ("cos", elementary.cos_f32, exact.check_cos)):
        lines += single_lines(name, function, check, cases.ANGLES, measured)
        for sweep in cases.ANGLE_SWEEPS:
            lines.append(sweep_line(name, function, check, sweep, measured))
    lines += rotary_lines(measured)
    lines += embedding_lines()
    return lines, measured


def read_bounded(path):
    with path.open("rb") as stream:
        content = stream.read(LONGEST_FILE + 1)
    if len(content) > LONGEST_FILE:
        sys.exit(f"position_oracle.py: {path}: longer than {LONGEST_FILE} bytes")
    return content.decode("utf-8")


def summary(lines, measured):
    """Counts are whole numbers; distances are in steps, or in shares of an allowance."""
    parts = [f"{name} {value}" if name.endswith("values") else f"{name} {float(value):.3f}"
             for name, value in sorted(measured.items())]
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
            sys.exit(f"position_oracle.py: {arguments.check}: {problem}")
    verb = "wrote" if arguments.write else "matches"
    print(f"Position oracle: {verb} {summary(lines, measured)}")


if __name__ == "__main__":
    main()
