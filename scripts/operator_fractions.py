"""Exact arithmetic for the checks of the oracle.

Fractions, with 60 decimal digits where a root or an exponential is needed, and the
step between two neighbouring 32-bit floats. operator_exact.py holds the checks.
"""
import math
from decimal import Decimal, localcontext
from fractions import Fraction

DIGITS = 60


def require(condition, message):
    if not condition:
        raise SystemExit(f"operator oracle: {message}")


def is_finite(value):
    return value == value and abs(value) != math.inf


def negative(value):
    """Whether the sign bit is set: true for -0.0 too."""
    return math.copysign(1.0, value) < 0.0


def ulp(exact):
    """The step between 32-bit floats at this magnitude; subnormal steps under 2^-126."""
    magnitude = abs(exact)
    if magnitude == 0:
        return Fraction(1, 1 << 149)
    exponent = magnitude.numerator.bit_length() - magnitude.denominator.bit_length()
    if Fraction(2) ** exponent > magnitude:
        exponent -= 1
    return Fraction(2) ** (max(exponent, -126) - 23)


def steps(value, exact):
    return abs(Fraction(value) - exact) / ulp(exact)


def decimal_of(fraction):
    return Decimal(fraction.numerator) / Decimal(fraction.denominator)


def exact_exp(x):
    with localcontext() as context:
        context.prec = DIGITS
        return Fraction(decimal_of(x).exp())


def exact_sqrt(x):
    with localcontext() as context:
        context.prec = DIGITS
        return Fraction(decimal_of(x).sqrt())
