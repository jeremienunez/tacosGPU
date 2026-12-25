"""Exact logarithms, sines and cosines for the checks of the position oracle.

Decimal numbers with 150 digits: pi from Machin's formula, the sine and the cosine from
their series after the whole turns are taken away. Nothing here is shared with the
functions that are checked: other numbers, another formula, another reduction. The
rounding of a fraction to 32 bits is done on whole numbers, without the processor's.
"""
import math
from decimal import Decimal, localcontext
from fractions import Fraction
from functools import lru_cache

from operator_fractions import decimal_of


def require(condition, message):
    if not condition:
        raise SystemExit(f"position oracle: {message}")

# A 32-bit float is under 3.5e38: 39 digits for the turns, more than 100 for the angle.
DIGITS = 150
# Half a step over the largest 32-bit float: from there on a result is infinite.
OVERFLOW = Fraction((1 << 25) - 1, 1 << 25) * (1 << 128)
_PI = []


def arctan_inverse(n):
    """atan(1 / n) = 1/n - 1/(3 n^3) + 1/(5 n^5) - ..."""
    power = Decimal(1) / n
    total, square, k = power, n * n, 0
    while True:
        k += 1
        power = -power / square
        term = power / (2 * k + 1)
        if total + term == total:
            return total
        total += term


def pi():
    if not _PI:
        with localcontext() as context:
            context.prec = DIGITS + 10
            _PI.append(16 * arctan_inverse(5) - 4 * arctan_inverse(239))
    return _PI[0]


def series(x, first, start):
    """first - first x^2 / ((start+1)(start+2)) + ...: the sine or the cosine series."""
    total, term, k, square = first, first, start, x * x
    while True:
        term = -term * square / ((k + 1) * (k + 2))
        k += 2
        if total + term == total:
            return total
        total += term


@lru_cache(maxsize=32768)
def exact_sin_cos(x):
    """The sine and the cosine of a fraction, as fractions good to 60 digits or more: the
    digits of its whole turns are added to the 70 that the angle is computed with."""
    whole = max(0, x.numerator.bit_length() - x.denominator.bit_length())
    with localcontext() as context:
        context.prec = min(DIGITS, 70 + whole * 3 // 10)
        angle = decimal_of(x)
        turn = 2 * pi()
        rest = angle - (angle / turn).to_integral_value() * turn
        return Fraction(series(rest, rest, 1)), Fraction(series(rest, Decimal(1), 0))


def exact_ln(x):
    with localcontext() as context:
        context.prec = 60
        return Fraction(decimal_of(x).ln())


def exact_power(base, exponent):
    """base to the exponent, both fractions."""
    with localcontext() as context:
        context.prec = 60
        return Fraction((decimal_of(exponent) * decimal_of(base).ln()).exp())


def nearest_f32(exact):
    """The 32-bit float nearest to a fraction, ties to the even one, on whole numbers."""
    if exact == 0:
        return 0.0
    magnitude = abs(exact)
    if magnitude >= OVERFLOW:
        return math.copysign(math.inf, exact)
    exponent = magnitude.numerator.bit_length() - magnitude.denominator.bit_length()
    if Fraction(2) ** exponent > magnitude:
        exponent -= 1
    step = Fraction(2) ** (max(exponent, -126) - 23)
    count = magnitude / step
    whole = count.numerator // count.denominator
    rest = count - whole
    if rest > Fraction(1, 2) or (rest == Fraction(1, 2) and whole % 2):
        whole += 1
    return math.copysign(float(whole * step), exact)
