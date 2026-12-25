"""The row operators and their two elementary functions, written a second time.

Each function follows docs/OPERATORS.md operation for operation, in Python, with the
32-bit arithmetic of operator_float32.py. It shares no code with the Rust crate. Fed
with the same values it must give the same 32-bit words on every machine: the fixture
that the Rust tests read is written from here.
"""
import math

from operator_float32 import add, div, mul, sub, to_f32

# The two parts of ln 2 and its inverse, as 64-bit floats. hex() pins them.
LN2_HIGH = 0.6931471803691238
LN2_LOW = 1.9082149292705877e-10
INVERSE_LN2 = 1.4426950408889634
TERMS = 13
assert LN2_HIGH.hex() == "0x1.62e42fee00000p-1"
assert LN2_LOW.hex() == "0x1.a39ef35793c76p-33"
assert INVERSE_LN2.hex() == "0x1.71547652b82fep+0"


class Refused(Exception):
    """The operator refuses these values; the text is the name of the Rust error."""


def is_finite(value):
    return value == value and abs(value) != math.inf


def require_finite(values, error):
    if not all(is_finite(value) for value in values):
        raise Refused(error)


def sqrt_f32(x):
    """Correctly rounded. Negative values give NaN; zeros, infinity and NaN come back."""
    if x != x or x == 0.0 or x == math.inf:
        return x
    if x < 0.0:
        return math.nan
    return to_f32(math.sqrt(x))


def exp_wide(x):
    """e to the x in 64 bits: x = k ln 2 + r, then a sum of 14 terms in r."""
    z = x * INVERSE_LN2
    k = int(z + (0.5 if z >= 0.0 else -0.5))
    r = (x - k * LN2_HIGH) - k * LN2_LOW
    total = 1.0
    for n in range(TERMS, 0, -1):
        total = 1.0 + r * total / n
    return math.ldexp(total, k)


def exp_f32(x):
    """e to the x: the 64-bit sum of exp_wide, rounded once to 32 bits."""
    if x != x:
        return x
    if x > 89.0:
        return math.inf
    if x < -104.0:
        return 0.0
    return to_f32(exp_wide(x))


def rms_norm(values, gain, epsilon):
    """Each row of len(gain) values: divide by the root of its mean square, times the gain."""
    if not gain or not values or len(values) % len(gain):
        raise Refused("InvalidLength")
    if not (is_finite(epsilon) and epsilon >= 0.0):
        raise Refused("InvalidEpsilon")
    require_finite(gain, "InvalidScale")
    require_finite(values, "NonFiniteInput")
    result = []
    for start in range(0, len(values), len(gain)):
        row = values[start:start + len(gain)]
        total = 0.0
        for x in row:
            total += mul(x, x)
        level = add(to_f32(total / len(row)), epsilon)
        if not (level > 0.0 and is_finite(level)):
            raise Refused("NonFiniteOutput")
        scale = div(1.0, sqrt_f32(level))
        result.extend(mul(mul(x, scale), g) for x, g in zip(row, gain))
    require_finite(result, "NonFiniteOutput")
    return result


def swiglu(gate, up):
    """gate / (1 + e^-gate) * up, value by value."""
    if not gate or len(gate) != len(up):
        raise Refused("InvalidLength")
    require_finite(gate + up, "NonFiniteInput")
    result = [mul(div(g, add(1.0, exp_f32(-g))), u) for g, u in zip(gate, up)]
    require_finite(result, "NonFiniteOutput")
    return result


def softmax(scores):
    """e^(score - max), divided by their sum; the sum is kept in 64 bits."""
    if not scores:
        raise Refused("InvalidLength")
    require_finite(scores, "NonFiniteInput")
    highest = max(scores)
    powers = [exp_f32(sub(score, highest)) for score in scores]
    total = 0.0
    for power in powers:
        total += power
    scale = to_f32(1.0 / total)
    return [mul(power, scale) for power in powers]


def add_rows(state, update):
    """state + update, value by value."""
    if not state or len(state) != len(update):
        raise Refused("InvalidLength")
    require_finite(state + update, "NonFiniteInput")
    result = [add(s, u) for s, u in zip(state, update)]
    require_finite(result, "NonFiniteOutput")
    return result
