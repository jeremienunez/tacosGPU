"""How far the mirror is from exact arithmetic, operator by operator.

Each check stops the oracle when a value leaves what docs/OPERATORS.md states: its
distance to the exact value, its sign, a zero where the exact value is zero, a NaN only
where there is no result. It returns the distance it measured, in steps of the last
32-bit digit of the exact value (ulp). `None` means: no value in the stated range.
The exact values are computed on fractions, in operator_fractions.py.
"""
import math
from fractions import Fraction

from operator_float32 import bits, from_bits
from operator_fractions import exact_exp, exact_sqrt, is_finite, negative, require, steps, ulp

# ln of the largest 32-bit float. Its neighbours among the 32-bit floats are 7.6e-6 away.
LN_LARGEST = 88.72283905206835
# Past these the exponential is exactly zero, or exactly infinity.
EXP_FIRST, EXP_LAST = -104.0, 89.0
SMALLEST_NORMAL = Fraction(1, 1 << 126)
# A product or a quotient smaller than SMALL is rounded to a multiple of 2^-149, the step
# of the subnormal floats and of the first normal ones. It can be wrong by half of that,
# HALF_SMALLEST, whatever its own size: all its digits when it is smaller still. The next
# product multiplies that error.
SMALL = Fraction(1, 1 << 125)
HALF_SMALLEST = Fraction(1, 1 << 150)
# Stated distances, in ulp. A sum or a root is correctly rounded: half a step.
EXP_STEPS, RMS_NORM_STEPS, SWIGLU_STEPS, ADD_STEPS = 1, 6, 5, Fraction(1, 2)
# Under this mean square plus epsilon, 32-bit squares lose their digits: no distance stated.
RMS_NORM_FLOOR = Fraction(1, 1 << 100)
# Under these, e^gate and e^(score - max) are at the bottom of the 32-bit range: no
# distance is stated, only how close to zero the result is, and a zero for a gate at
# -88.73 or under.
GATE_FLOOR, SCORE_FLOOR = Fraction(-88), Fraction(-87)
GATE_TAIL = Fraction(1, 1 << 120)
SCORE_TAIL = Fraction(1, 1 << 125)
# The probabilities of a row add up to 1 within this.
SUM_TO_ONE = Fraction(1, 1 << 22)


def check_sqrt(x, y):
    """y is the 32-bit float nearest to the root of x, and it is positive: x lies between
    the squares of the two midpoints around y. Integers only, no rounded root. A negative
    value and a NaN have no root; zeros and infinity come back as they are, sign included."""
    if x != x or x < 0.0:
        require(y != y, f"sqrt({x!r}) = {y!r}, not NaN")
        return Fraction(0)
    if x == 0.0 or x == math.inf:
        require(bits(y) == bits(x), f"sqrt({x!r}) = {y!r}")
        return Fraction(0)
    # The root of a 32-bit float is under 2^64: both neighbours of y are finite.
    require(y == y and 0.0 < y < 2.0 ** 64, f"sqrt({x!r}) = {y!r} is not a positive root")
    word = bits(y)
    below = (Fraction(y) + Fraction(from_bits(word - 1))) / 2
    above = (Fraction(y) + Fraction(from_bits(word + 1))) / 2
    require(below * below < Fraction(x) < above * above, f"sqrt({x!r}) = {y!r} is not the nearest")
    return Fraction(1, 2)


def check_exp(x, y):
    """One of the two 32-bit floats around e^x, never negative. Returns the distance in
    steps. NaN gives NaN; the result is infinite only over the largest float, and it is
    exactly zero or infinity past the ends of the range."""
    if x != x:
        require(y != y, f"exp(NaN) = {y!r}")
        return Fraction(0)
    require(y == y and not negative(y), f"exp({x!r}) = {y!r} is not zero or a positive number")
    # e^0 is the one result that is a 32-bit float: the float just under 1 is not it.
    require(x != 0.0 or y == 1.0, "exp(0) must equal 1")
    if x < EXP_FIRST or x > EXP_LAST:
        require(y == (0.0 if x < 0.0 else math.inf), f"exp({x!r}) = {y!r} past the ends of the range")
        return Fraction(0)
    if y == math.inf:
        require(x > LN_LARGEST, f"exp({x!r}) = {y!r}")
        return Fraction(0)
    exact = exact_exp(Fraction(x))
    distance = steps(y, exact)
    require(distance < EXP_STEPS, f"exp({x!r}) = {y!r} is {float(distance)} steps away")
    return distance


def require_results(name, result, count):
    """As many results as values, and none that is infinite or NaN."""
    require(len(result) == count, f"{name}: {len(result)} results for {count} values")
    require(all(is_finite(y) for y in result), f"{name}: a result is not a finite number")


def require_sign(name, y, minus, zero):
    """A result has the sign of the exact value, and is a zero when the exact value is."""
    require(negative(y) == minus and (y == 0.0 or not zero), f"{name}: {y!r} has the wrong sign or is not zero")


def within(name, y, exact, stated, lost):
    """The distance to the exact value, in steps: at most the stated steps, plus what an
    intermediate value smaller than SMALL has lost."""
    distance = abs(Fraction(y) - exact)
    require(distance <= stated * ulp(exact) + lost, f"{name}: {y!r} is {float(distance / ulp(exact))} steps away")
    return distance / ulp(exact)


def check_rms_norm(values, gain, epsilon, result):
    """The largest distance where the 6 steps are stated: where `x * scale` is not SMALL.
    Where it is, the gain multiplies what that product lost."""
    require_results("rms_norm", result, len(values))
    worst = None
    width = len(gain)
    for start in range(0, len(values), width):
        row = [Fraction(x) for x in values[start:start + width]]
        level = sum(x * x for x in row) / width + Fraction(epsilon)
        require(level > 0, "rms_norm: a row of zeros with an epsilon of zero has no result")
        root = exact_sqrt(level)
        for index, g in enumerate(gain):
            x, y = values[start + index], result[start + index]
            zero = x == 0.0 or g == 0.0
            require_sign("rms_norm", y, negative(x) != negative(g), zero)
            if zero or level < RMS_NORM_FLOOR:
                continue
            small = abs(Fraction(x) / root) < SMALL
            lost = HALF_SMALLEST * abs(Fraction(g)) if small else 0
            distance = within("rms_norm", y, Fraction(x) * Fraction(g) / root, RMS_NORM_STEPS, lost)
            if not small:
                worst = max(worst or distance, distance)
    return worst


def check_swiglu(gate, up, result):
    """The largest distance where the 5 steps are stated: where `gate / (1 + e^-gate)` is
    not SMALL. Where it is, the other value multiplies what that quotient lost."""
    require_results("swiglu", result, len(gate))
    worst = None
    for g, u, y in zip(gate, up, result):
        # At -88.73 and under, e^-gate is infinite in 32 bits and the quotient is a zero.
        zero = g == 0.0 or u == 0.0 or g <= -88.73
        require_sign("swiglu", y, negative(g) != negative(u), zero)
        if zero:
            continue
        if Fraction(g) < GATE_FLOOR:
            require(abs(Fraction(y)) <= GATE_TAIL * abs(Fraction(u)), f"swiglu: {y!r} for gate {g!r}")
            continue
        quotient = Fraction(g) / (1 + exact_exp(-Fraction(g)))
        small = abs(quotient) < SMALL
        lost = HALF_SMALLEST * abs(Fraction(u)) if small else 0
        distance = within("swiglu", y, quotient * Fraction(u), SWIGLU_STEPS, lost)
        if not small:
            worst = max(worst or distance, distance)
    return worst


def softmax_allowance(difference, count):
    """Relative distance allowed to one probability: (6 + |score - max| + ln n) * 2^-24."""
    return Fraction(6 + abs(float(difference)) + math.log(count)) / (1 << 24)


def check_softmax(scores, result):
    """Returns the largest share of the allowance that a probability used."""
    require_results("softmax", result, len(scores))
    require(all(0.0 <= y <= 1.0 and not negative(y) for y in result),
            "softmax: a probability is not between 0 and 1")
    require(abs(sum(Fraction(y) for y in result) - 1) <= SUM_TO_ONE,
            "softmax: the probabilities do not add up to 1 within 2^-22")
    highest = max(Fraction(score) for score in scores)
    differences = [Fraction(score) - highest for score in scores]
    powers = [exact_exp(d) for d in differences]
    total = sum(powers)
    worst = None
    for difference, power, y in zip(differences, powers, result):
        exact = power / total
        if difference < SCORE_FLOOR or exact < SMALLEST_NORMAL:
            # More than 104 under, e^(score - max) is exactly zero, and so is the probability.
            require(Fraction(y) < SCORE_TAIL and (y == 0.0 or difference >= EXP_FIRST),
                    f"softmax: {y!r} for a score {float(difference)} under")
            continue
        share = abs(Fraction(y) - exact) / exact / softmax_allowance(difference, len(scores))
        require(share <= 1, f"softmax: {y!r} uses {float(share)} of its allowance")
        worst = max(worst or share, share)
    return worst


def check_add(state, update, result):
    require_results("add", result, len(state))
    worst = Fraction(0)
    for s, u, y in zip(state, update, result):
        exact = Fraction(s) + Fraction(u)
        if exact == 0:
            # IEEE 754: a sum that is zero is +0, unless both terms are -0.
            require_sign("add", y, negative(s) and negative(u), True)
            continue
        distance = steps(y, exact)
        require(distance <= ADD_STEPS, f"add: {y!r} is {float(distance)} steps away")
        # IEEE 754: halfway between two floats, the sum is the one whose last bit is 0.
        require(distance < ADD_STEPS or bits(y) % 2 == 0, f"add: {y!r} is a tie rounded to the odd float")
        worst = max(worst, distance)
    return worst
