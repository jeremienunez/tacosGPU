"""How far the mirror is from exact arithmetic, operator by operator.

The exact values are computed on fractions, with 60 decimal digits where a root or an
exponential is needed. Each check stops the oracle when a value leaves the distance
that docs/OPERATORS.md states, and returns the distance it measured, in steps of the
last 32-bit digit of the exact value (ulp). `None` means: outside the stated range.
"""
import math
from decimal import Decimal, localcontext
from fractions import Fraction

from operator_float32 import bits, from_bits

DIGITS = 60
# ln of the largest 32-bit float. Its neighbours among the 32-bit floats are 7.6e-6 away.
LN_LARGEST = 88.72283905206835
SMALLEST_NORMAL = Fraction(1, 1 << 126)
# Stated distances, in ulp. A sum or a root is correctly rounded: half a step.
EXP_STEPS, RMS_NORM_STEPS, SWIGLU_STEPS, ADD_STEPS = 1, 6, 5, Fraction(1, 2)
# Under this mean square plus epsilon, 32-bit squares lose their digits: no distance stated.
RMS_NORM_FLOOR = Fraction(1, 1 << 100)
# Under these, e^gate and e^(score - max) are at the bottom of the 32-bit range: no
# distance is stated, only how close to zero the result is.
GATE_FLOOR, SCORE_FLOOR = Fraction(-88), Fraction(-87)
GATE_TAIL = Fraction(1, 1 << 120)
SCORE_TAIL = Fraction(1, 1 << 125)


def require(condition, message):
    if not condition:
        raise SystemExit(f"operator oracle: {message}")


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


def check_sqrt(x, y):
    """y is the 32-bit float nearest to the root of x: x lies between the squares of the
    two midpoints around y. Integers only, no rounded root."""
    if x == 0.0:
        require(y == 0.0, f"sqrt({x!r}) = {y!r}")
        return Fraction(0)
    word = bits(y)
    below = (Fraction(y) + Fraction(from_bits(word - 1))) / 2
    above = (Fraction(y) + Fraction(from_bits(word + 1))) / 2
    require(below * below < Fraction(x) < above * above, f"sqrt({x!r}) = {y!r} is not the nearest")
    return Fraction(1, 2)


def check_exp(x, y):
    """One of the two 32-bit floats around e^x. Returns the distance in steps."""
    if y == math.inf:
        require(x > LN_LARGEST, f"exp({x!r}) is infinite under the largest float")
        return Fraction(0)
    exact = exact_exp(Fraction(x))
    distance = steps(y, exact)
    require(distance < EXP_STEPS, f"exp({x!r}) = {y!r} is {float(distance)} steps away")
    return distance


def check_rms_norm(values, gain, epsilon, result):
    worst = None
    width = len(gain)
    for start in range(0, len(values), width):
        row = [Fraction(x) for x in values[start:start + width]]
        level = sum(x * x for x in row) / width + Fraction(epsilon)
        if level < RMS_NORM_FLOOR:
            continue
        root = exact_sqrt(level)
        for x, g, y in zip(row, gain, result[start:start + width]):
            exact = x * Fraction(g) / root
            if abs(exact) < SMALLEST_NORMAL:
                continue
            distance = steps(y, exact)
            require(distance <= RMS_NORM_STEPS, f"rms_norm: {y!r} is {float(distance)} steps away")
            worst = max(worst or distance, distance)
    return worst


def check_swiglu(gate, up, result):
    worst = None
    for g, u, y in zip(gate, up, result):
        if Fraction(g) < GATE_FLOOR:
            require(abs(Fraction(y)) <= GATE_TAIL * abs(Fraction(u)), f"swiglu: {y!r} for gate {g!r}")
            continue
        exact = Fraction(g) / (1 + exact_exp(-Fraction(g))) * Fraction(u)
        if abs(exact) < SMALLEST_NORMAL:
            continue
        distance = steps(y, exact)
        require(distance <= SWIGLU_STEPS, f"swiglu: {y!r} is {float(distance)} steps away")
        worst = max(worst or distance, distance)
    return worst


def softmax_allowance(difference, count):
    """Relative distance allowed to one probability: (6 + |score - max| + ln n) * 2^-24."""
    return Fraction(6 + abs(float(difference)) + math.log(count)) / (1 << 24)


def check_softmax(scores, result):
    """Returns the largest share of the allowance that a probability used."""
    highest = max(Fraction(score) for score in scores)
    differences = [Fraction(score) - highest for score in scores]
    powers = [exact_exp(d) for d in differences]
    total = sum(powers)
    worst = None
    for difference, power, y in zip(differences, powers, result):
        exact = power / total
        if difference < SCORE_FLOOR or exact < SMALLEST_NORMAL:
            require(Fraction(y) < SCORE_TAIL, f"softmax: {y!r} for a score {float(difference)} under")
            continue
        share = abs(Fraction(y) - exact) / exact / softmax_allowance(difference, len(scores))
        require(share <= 1, f"softmax: {y!r} uses {float(share)} of its allowance")
        worst = max(worst or share, share)
    return worst


def check_add(state, update, result):
    worst = Fraction(0)
    for s, u, y in zip(state, update, result):
        distance = steps(y, Fraction(s) + Fraction(u))
        require(distance <= ADD_STEPS, f"add: {y!r} is {float(distance)} steps away")
        worst = max(worst, distance)
    return worst
