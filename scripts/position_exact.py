"""How far the logarithm, the sine and the cosine are from exact arithmetic.

Each check stops the oracle when a value leaves what docs/POSITIONS.md states: the
results that are fixed exactly first, then the sign, then the distance to the exact
value. It then requires the word itself: the 32-bit float nearest to the exact value,
so that a second writing that is one word off is not written to the fixture. It
returns the distance, in steps of the last 32-bit digit of the exact value.
"""
import math
from fractions import Fraction

from operator_float32 import bits
from operator_fractions import is_finite, negative, steps
from position_fractions import exact_ln, exact_sin_cos, nearest_f32, require

# Stated distance, in steps: one of the two 32-bit floats around the exact value.
LN_STEPS = SINE_STEPS = COSINE_STEPS = 1
# Three logarithms of the fixture are not the nearest float but the other one around the
# exact value, which is within a billionth of a step of the middle of the two: the sum
# in 64 bits falls on the other side. Word of the value, word of its logarithm.
LN_NOT_NEAREST = {0x3C413D3A: 0xC08E1590, 0x41178FEB: 0x400FE5E8, 0x6F31A8EC: 0x42845A88}


def fixed_word(name, x, y, exact, listed=None):
    """The word that exact arithmetic fixes: the nearest 32-bit float, or the listed word
    for a listed value, which is refused if it is the nearest after all."""
    nearest, other = nearest_f32(exact), (listed or {}).get(bits(x))
    if other is None:
        require(bits(y) == bits(nearest), f"{name}({x!r}) = {y!r} is not the nearest float, {nearest!r}")
    else:
        require(other != bits(nearest), f"{name}({x!r}) is listed as not the nearest float, and it is")
        require(bits(y) == other, f"{name}({x!r}) = {y!r} is not the listed word {other:08x}")


def check_ln(x, y):
    """NaN for a NaN or a negative value, minus infinity for a zero, infinity for infinity,
    exactly zero for 1. Elsewhere a finite number with the sign of the exact value."""
    if x != x or x < 0.0:
        require(y != y, f"ln({x!r}) = {y!r}, not NaN")
        return Fraction(0)
    if x == 0.0 or x == math.inf:
        require(y == (-math.inf if x == 0.0 else math.inf), f"ln({x!r}) = {y!r}")
        return Fraction(0)
    if x == 1.0:
        # ln 1 is the one result that is a 32-bit float: a positive zero.
        require(bits(y) == 0, f"ln(1) = {y!r} must be a positive zero")
        return Fraction(0)
    require(is_finite(y) and y != 0.0 and negative(y) == (x < 1.0),
            f"ln({x!r}) = {y!r} is zero, not finite or has the wrong sign")
    exact = exact_ln(Fraction(x))
    distance = steps(y, exact)
    require(distance < LN_STEPS, f"ln({x!r}) = {y!r} is {float(distance)} steps away")
    fixed_word("ln", x, y, exact, LN_NOT_NEAREST)
    return distance


def check_turn(name, x, y, exact, stated):
    """A sine or a cosine away from zero: between -1 and 1, never a zero, with the sign of
    the exact value, under the stated distance, and the nearest float."""
    require(is_finite(y) and -1.0 <= y <= 1.0, f"{name}({x!r}) = {y!r} is not between -1 and 1")
    require(y != 0.0 and negative(y) == (exact < 0), f"{name}({x!r}) = {y!r} is zero or has the wrong sign")
    distance = steps(y, exact)
    require(distance < stated, f"{name}({x!r}) = {y!r} is {float(distance)} steps away")
    fixed_word(name, x, y, exact)
    return distance


def check_sin(x, y):
    """NaN for an infinity or a NaN; a zero comes back as it is, sign included."""
    if not is_finite(x):
        require(y != y, f"sin({x!r}) = {y!r}, not NaN")
        return Fraction(0)
    if x == 0.0:
        require(bits(y) == bits(x), f"sin({x!r}) = {y!r} must be the same zero")
        return Fraction(0)
    return check_turn("sin", x, y, exact_sin_cos(Fraction(x))[0], SINE_STEPS)


def check_cos(x, y):
    """NaN for an infinity or a NaN; exactly 1 for a zero."""
    if not is_finite(x):
        require(y != y, f"cos({x!r}) = {y!r}, not NaN")
        return Fraction(0)
    if x == 0.0:
        require(y == 1.0, "cos(0) must equal 1")
        return Fraction(0)
    return check_turn("cos", x, y, exact_sin_cos(Fraction(x))[1], COSINE_STEPS)
