#!/usr/bin/env python3
"""Write, or check, the expected results of the row operators.

The operators are written a second time in operator_mirror.py, from their definition
in docs/OPERATORS.md and without any Rust code. This script runs that second writing
on the values of operator_cases.py, checks every result against exact arithmetic
(operator_exact.py), and writes the 32-bit words that the Rust tests must find.

    operator_oracle.py --write <file.tsv>
    operator_oracle.py --check <file.tsv>

Needs Python 3.9 and nothing else. The lines are described in fixtures/operators/README.md.
"""
import argparse
import sys
from pathlib import Path

import operator_cases as cases
import operator_exact as exact
import operator_mirror as mirror
from operator_float32 import bits, fingerprint, from_bits, uniform
from operator_fractions import require

HEADER = [
    "# Expected results of the row operators, as 32-bit words. Tab-separated.",
    "# Written by scripts/operator_oracle.py: do not edit by hand.",
    "# Lines and fields are described in fixtures/operators/README.md.",
]
# One sweep value in this many is also compared with exact arithmetic.
EXACT_EVERY = 16
# The fixture is about 40 kB: a longer file is not one of them.
LONGEST_FILE = 1 << 20


def word(value):
    return "nan" if value != value else f"{bits(value):08x}"


def field(row):
    """A row as the fixture writes it: its words, or how it is drawn."""
    if isinstance(row, cases.Drawn):
        return f"draw:{row.count}:{row.seed:08x}:{word(row.low)}:{word(row.high)}"
    return ",".join(word(value) for value in row)


def values_of(row):
    if isinstance(row, cases.Drawn):
        return uniform(row.count, row.seed, row.low, row.high)
    return list(row)


def expected(rows, result):
    """Every word when the rows are written out, a fingerprint when one is drawn."""
    if any(isinstance(row, cases.Drawn) for row in rows):
        return f"fnv:{fingerprint(result):016x}"
    return field(result)


def single_lines(name, function, check, values, measured):
    """Every value goes through its check, which knows the values that have no result."""
    lines = []
    for x in values:
        y = function(x)
        measured[name] = max(measured.get(name, 0), check(x, y))
        lines.append(f"{name}\t{word(x)}\t{word(y)}")
    return lines


def sweep_line(name, function, check, sweep, measured):
    results = []
    for index, value in enumerate(range(sweep.first, sweep.last + 1, sweep.step)):
        x = from_bits(value)
        y = function(x)
        # Every swept value has a result: a NaN is refused wherever it is.
        require(y == y, f"{name}({x!r}) is NaN")
        if index % EXACT_EVERY == 0:
            measured[name] = max(measured.get(name, 0), check(x, y))
        results.append(y)
    measured[name + " values"] = measured.get(name + " values", 0) + len(results)
    return (f"{name}_sweep\t{sweep.first:08x}\t{sweep.last:08x}\t{sweep.step}\t{len(results)}"
            f"\tfnv:{fingerprint(results):016x}")


def note(measured, name, distance):
    if distance is not None:
        measured[name] = max(measured.get(name, 0), distance)


def build():
    """The lines of the fixture and what was measured on the way."""
    measured = {}
    lines = list(HEADER)
    lines += single_lines("sqrt", mirror.sqrt_f32, exact.check_sqrt,
                          [x for x in cases.SQRT_VALUES], measured)
    lines.append(sweep_line("sqrt", mirror.sqrt_f32, exact.check_sqrt, cases.SQRT_SWEEP, measured))
    lines += single_lines("exp", mirror.exp_f32, exact.check_exp, cases.EXP_VALUES, measured)
    for sweep in cases.EXP_SWEEPS:
        lines.append(sweep_line("exp", mirror.exp_f32, exact.check_exp, sweep, measured))
    for name, epsilon, gain, values in cases.RMS_NORM:
        g, v = values_of(gain), values_of(values)
        result = mirror.rms_norm(v, g, epsilon)
        note(measured, "rms_norm", exact.check_rms_norm(v, g, epsilon, result))
        lines.append(f"rms_norm\t{name}\t{word(epsilon)}\t{field(gain)}\t{field(values)}"
                     f"\t{expected((gain, values), result)}")
    for name, gate, up in cases.SWIGLU:
        g, u = values_of(gate), values_of(up)
        result = mirror.swiglu(g, u)
        note(measured, "swiglu", exact.check_swiglu(g, u, result))
        lines.append(f"swiglu\t{name}\t{field(gate)}\t{field(up)}\t{expected((gate, up), result)}")
    for name, scores in cases.SOFTMAX:
        s = values_of(scores)
        result = mirror.softmax(s)
        note(measured, "softmax", exact.check_softmax(s, result))
        lines.append(f"softmax\t{name}\t{field(scores)}\t{expected((scores,), result)}")
    for name, state, update in cases.ADD:
        s, u = values_of(state), values_of(update)
        result = mirror.add_rows(s, u)
        note(measured, "add", exact.check_add(s, u, result))
        lines.append(f"add\t{name}\t{field(state)}\t{field(update)}"
                     f"\t{expected((state, update), result)}")
    return lines, measured


def read_bounded(path):
    with path.open("rb") as stream:
        content = stream.read(LONGEST_FILE + 1)
    if len(content) > LONGEST_FILE:
        sys.exit(f"operator_oracle.py: {path}: longer than {LONGEST_FILE} bytes")
    return content.decode("utf-8")


def difference(lines, recorded):
    """What a recorded fixture says otherwise than the computed lines, or None."""
    for number, (ours, theirs) in enumerate(zip(lines, recorded), start=1):
        if ours != theirs:
            return f"line {number} differs: {theirs[:60]!r}, computed {ours[:60]!r}"
    if len(lines) != len(recorded):
        return f"{len(recorded)} lines, computed {len(lines)}"
    return None


def summary(lines, measured):
    """Counts are whole numbers; distances are in steps, or in shares of the allowance."""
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
            sys.exit(f"operator_oracle.py: {arguments.check}: {problem}")
    verb = "wrote" if arguments.write else "matches"
    print(f"Operator oracle: {verb} {summary(lines, measured)}")


if __name__ == "__main__":
    main()
