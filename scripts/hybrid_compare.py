"""Hold values against a record of the hybrid reference, under a named bound.

The bounds live in fixtures/hybrid/tolerances.tsv and nowhere else: a comparison names
the bound that it uses, and that file gives its operator and its value. `compare` names
the first value out of bounds, and refuses to hold a path under one activation rule
against the record of another. docs/HYBRID.md shows the same table.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
from functools import lru_cache
from pathlib import Path

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures" / "hybrid"
OBSERVED = "observed.tsv"
# How a bound is held: against the largest value of the wanted state, from below, or as
# the half-width of a window around a rounding tie.
SCALED, AT_LEAST, WITHIN = "scaled", "at_least", "within"
OPERATORS = (SCALED, AT_LEAST, WITHIN)


class Refused(Exception):
    """A record that cannot be written, or two sets of values that cannot be compared."""


def table(path):
    """The fields of the lines of a file, comments apart."""
    return [line.split("\t") for line in path.read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("#")]


@lru_cache(maxsize=None)
def tolerances(path=FIXTURES / "tolerances.tsv"):
    """The named bounds: operator, value as written, value as a number, what it bounds."""
    return {name: (operator, written, float(written), what)
            for name, operator, written, what in table(path)}


def observed(path=None):
    """What the scripts say of each bound: a measure and where, or why there is none."""
    return {name: (seen, where) for name, seen, where in table(path or FIXTURES / OBSERVED)}


def page():
    """The lines of the table of bounds that docs/HYBRID.md must show."""
    seen = observed()
    return [f"| `{name}` | {operator} | {written} | {what} | {', '.join(seen[name])} |"
            for name, (operator, written, _, what) in tolerances().items()]


def bound_of(name, operator):
    """A bound of the table, which must be held the way that the caller holds it."""
    if name not in tolerances():
        raise Refused(f"{name}: not a bound of tolerances.tsv")
    if tolerances()[name][0] != operator:
        raise Refused(f"{name}: a bound held as {tolerances()[name][0]}, not as {operator}")
    return tolerances()[name]


def over(name, value):
    """Refuse a measured value that falls under a bound held from below."""
    _, written, limit, what = bound_of(name, AT_LEAST)
    if not value >= limit:
        raise Refused(f"{name} is {value:.3e}, under {written}: {what}")


def compare(found, wanted, name):
    """Hold states against wanted ones under a named bound. Gives the largest gap seen, or
    refuses with the first value out of bounds. Both carry their activation rule."""
    _, written, limit, _ = bound_of(name, SCALED)
    if found["activation"] != wanted["activation"]:
        raise Refused(f"a {found['activation']} path is not compared with a {wanted['activation']} "
                      "record: each activation rule has its own record")
    worst = 0.0
    for state, values in wanted["states"].items():
        other = found["states"].get(state, [])
        if len(other) != len(values):
            raise Refused(f"state {state}: {len(other)} values, the record has {len(values)}")
        scale = max(map(abs, values)) or 1.0
        for at, (seen, value) in enumerate(zip(other, values)):
            if not abs(seen - value) / scale <= limit:
                raise Refused(f"state {state}, value {at}: {seen!r} for {value!r}, a gap of "
                              f"{abs(seen - value) / scale:.3e} over the bound {name} = {written} (scaled)")
            worst = max(worst, abs(seen - value) / scale)
    return worst
