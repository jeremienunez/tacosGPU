"""How far the rotary positions are from exact arithmetic, and the embedding rows.

The plan, the angles, the entries of a table and the rotation are computed again on
fractions, each operation rounded to 32 bits on whole numbers: the words of the mirror
must be those words. The logarithm of the magnitude and the cosine and the sine of each
angle are those of position_elementary.py, and each one that is used here goes through
its check of position_exact.py. The checks then measure what docs/POSITIONS.md states
about the exact values.
"""
import math
from fractions import Fraction

from operator_float32 import bits
from operator_fractions import is_finite, negative, steps
from position_elementary import ln_f32, sin_cos_f32
from position_exact import check_cos, check_ln, check_sin
from position_fractions import exact_ln, exact_power, exact_sin_cos, nearest_f32, pi, require

# Stated distances, in steps of the last 32-bit digit.
THETA_SCALE_STEPS, MAGNITUDE_STEPS, TABLE_STEPS = 1, 4, 3
STEP = Fraction(1, 1 << 24)
# A rotated value: each product is rounded, then their sum: 3 * 2^-24 of the two exact
# products covers the three roundings, and 2^-148 what products under 2^-125 lose.
ROTATION_SHARE, ROTATION_FLOOR = Fraction(3, 1 << 24), Fraction(1, 1 << 148)
# The pairs where the speed changes are whole numbers: this check needs the exact value
# to be at least this far from one.
WHOLE_MARGIN = Fraction(1, 1000)
THOUSANDTH = Fraction(nearest_f32(Fraction(1, 1000)))
TENTH = nearest_f32(Fraction(1, 10))
# Under 2^-126 a float is subnormal: a product that small loses digits.
SMALLEST_NORMAL = Fraction(1, 1 << 126)


def same_word(name, value, expected):
    require(bits(value) == bits(expected), f"{name}: {value!r} is not {expected!r}")


def exact_pair(head, context, turns, freq_base):
    """The pair that makes `turns` turns over the trained context, as a fraction."""
    exact = head * exact_ln(Fraction(context) / (turns * 2 * Fraction(pi()))) / (2 * exact_ln(Fraction(freq_base)))
    require(abs(exact - round(exact)) > WHOLE_MARGIN, f"pair {float(exact)} is too close to a whole number")
    return exact


def check_plan(head, freq_base, scaling, rotary):
    """Returns the distances of the step between pairs and of the magnitude, and the
    exact step and slower speed that check_table measures the angles against."""
    exponent = Fraction(nearest_f32(Fraction(-2) / Fraction(nearest_f32(Fraction(head)))))
    power = exact_power(Fraction(freq_base), exponent)
    step_distance = steps(rotary.theta_scale, power)
    # A base just over 1 gives a power that rounds to exactly 1: that step is a right one.
    require(0.0 < rotary.theta_scale <= 1.0 and step_distance < THETA_SCALE_STEPS,
            f"plan: step {rotary.theta_scale!r} is {float(step_distance)} steps away")
    same_word("plan: step, the float nearest to the exact power", rotary.theta_scale, nearest_f32(power))
    if scaling is None:
        require(rotary.freq_scale == 1.0 and rotary.ramp is None and rotary.magnitude == 1.0,
                "plan: without extension the speed and the magnitude are exactly 1")
        return step_distance, None, power, Fraction(1)
    factor = Fraction(scaling.factor)
    same_word("plan: slower speed", rotary.freq_scale, nearest_f32(1 / factor))
    low = max(0, math.floor(exact_pair(head, scaling.original_context, 32, freq_base)))
    high = min(head - 1, math.ceil(exact_pair(head, scaling.original_context, 1, freq_base)))
    require(rotary.ramp == (low, high), f"plan: pairs {rotary.ramp!r}, exact ({low}, {high})")
    if factor == 1:
        require(rotary.magnitude == 1.0, "plan: a factor of 1 gives a magnitude of exactly 1")
        return step_distance, Fraction(0), power, 1 / factor
    magnitude_distance = steps(rotary.magnitude, 1 + exact_ln(factor) / 10)
    require(magnitude_distance <= MAGNITUDE_STEPS,
            f"plan: magnitude {rotary.magnitude!r} is {float(magnitude_distance)} steps away")
    # The three steps of the magnitude, on fractions: w, times 1 / w, times w.
    stretch = nearest_f32(1 / Fraction(rotary.freq_scale))
    logarithm = ln_f32(stretch)
    check_ln(stretch, logarithm)
    w = total(1.0, product(TENTH, logarithm))
    same_word("plan: magnitude", rotary.magnitude, product(product(w, nearest_f32(1 / Fraction(w))), w))
    return step_distance, magnitude_distance, power, 1 / factor


def product(a, b):
    """a * b rounded to 32 bits; a zero has the sign that the two signs give."""
    value = nearest_f32(Fraction(a) * Fraction(b))
    return math.copysign(0.0, -1.0 if negative(a) != negative(b) else 1.0) if value == 0.0 else value


def total(a, b):
    """a + b rounded to 32 bits; a zero is negative only when both terms are."""
    exact = Fraction(a) + Fraction(b)
    if exact == 0:
        return -0.0 if negative(a) and negative(b) else 0.0
    return nearest_f32(exact)


def mix_of(rotary, pair):
    """The share of the full speed in the angle of one pair, as an exact fraction."""
    low, high = (Fraction(bound) for bound in rotary.ramp)
    return 1 - min(Fraction(1), max(Fraction(0), (pair - low) / max(THOUSANDTH, high - low)))


def angle_again(rotary, pair, theta):
    """The angle of one pair, each operation rounded to 32 bits on whole numbers."""
    slower = product(rotary.freq_scale, theta)
    if rotary.ramp is None:
        return slower
    low, high = rotary.ramp
    width = max(Fraction(THOUSANDTH), Fraction(high) - Fraction(low))
    y = nearest_f32((Fraction(nearest_f32(Fraction(pair))) - Fraction(low)) / Fraction(nearest_f32(width)))
    mix = nearest_f32(1 - min(Fraction(1), max(Fraction(0), Fraction(y))))
    return total(product(slower, nearest_f32(1 - Fraction(mix))), product(theta, mix))


def check_table(rotary, position, used_angles, entries, power, slower):
    """Every angle and every entry is the word that the same operations give on fractions.
    Returns the largest distance of an entry to the exact magnitude times the cosine or
    the sine of its angle, and the largest share an angle used of (3 pair + 8) * 2^-24,
    its stated relative distance to position * step^pair at the exact speed. That
    distance is stated where neither the slower speed nor the slower angle is subnormal."""
    require(len(entries) == rotary.head == 2 * len(used_angles) and all(map(is_finite, entries)),
            f"table: {len(entries)} entries for a head of {rotary.head}, or one that is not finite")
    theta = nearest_f32(Fraction(position))
    first, worst, used = Fraction(theta), Fraction(0), Fraction(0)
    for pair, angle in enumerate(used_angles):
        same_word(f"table: angle of pair {pair}", angle, angle_again(rotary, pair, theta))
        mix = None if rotary.ramp is None else mix_of(rotary, pair)
        slow_angle = product(rotary.freq_scale, theta)
        # Where the speed does not change, the angle is the full one or the slower one.
        if mix == 1:
            same_word(f"table: full angle of pair {pair}", angle, theta)
        if mix == 0:
            same_word(f"table: slower angle of pair {pair}", angle, slow_angle)
        ideal = first * power ** pair * (1 if mix is None else slower + (1 - slower) * mix)
        sine, cosine = sin_cos_f32(angle)
        # The sine and the cosine that the entries are built from are fixed words too.
        check_sin(angle, sine), check_cos(angle, cosine)
        same_word(f"table: cosine of pair {pair}", entries[2 * pair], product(cosine, rotary.magnitude))
        same_word(f"table: sine of pair {pair}", entries[2 * pair + 1], product(sine, rotary.magnitude))
        if ideal == 0:
            # Position 0: no turn. The cosine is the magnitude and the sine a positive zero.
            same_word("table: cosine at angle 0", entries[2 * pair], rotary.magnitude)
            same_word("table: sine at angle 0", entries[2 * pair + 1], 0.0)
        else:
            if min(Fraction(rotary.freq_scale), abs(Fraction(slow_angle))) >= SMALLEST_NORMAL:
                used = max(used, abs(Fraction(angle) - ideal) / (ideal * (3 * pair + 8) * STEP))
            exact = exact_sin_cos(Fraction(angle))
            for entry, value in zip(entries[2 * pair:2 * pair + 2], reversed(exact)):
                worst = max(worst, steps(entry, value * Fraction(rotary.magnitude)))
        theta = product(theta, rotary.theta_scale)
    require(worst <= TABLE_STEPS and used <= 1, f"table: {float(worst)} steps, {float(used)} of the angle allowance")
    return worst, used


def check_rotate(values, entries, result):
    """Every word is the one that exact products, rounded one by one, give. Returns the
    largest share used of 3 * 2^-24 (|x0 c| + |x1 s|) + 2^-148, the stated distance to the
    exact rotation."""
    require(len(result) == len(values) and all(is_finite(y) for y in result),
            f"rotate: {len(result)} results for {len(values)} values, or one that is not finite")
    half, worst = len(entries) // 2, Fraction(0)
    for start in range(0, len(values), len(entries)):
        for j in range(half):
            c, s = entries[2 * j], entries[2 * j + 1]
            x0, x1 = values[start + j], values[start + j + half]
            first, second = result[start + j], result[start + j + half]
            same_word("rotate", first, total(product(x0, c), -product(x1, s)))
            same_word("rotate", second, total(product(x0, s), product(x1, c)))
            pairs = ((first, Fraction(x0) * Fraction(c), -Fraction(x1) * Fraction(s)),
                     (second, Fraction(x0) * Fraction(s), Fraction(x1) * Fraction(c)))
            for y, a, b in pairs:
                allowed = ROTATION_SHARE * (abs(a) + abs(b)) + ROTATION_FLOOR
                worst = max(worst, abs(Fraction(y) - (a + b)) / allowed)
    require(worst <= 1, f"rotate: {float(worst)} of the allowance")
    return worst


def scale_of(block):
    """The 16-bit scale of a block as a float, from its bits: sign, exponent, fraction."""
    half = int.from_bytes(block[:2], "little")
    exponent, fraction = (half >> 10) & 31, half & 1023
    require(exponent != 31, "embedding: a scale of the table is infinite or NaN")
    size = Fraction(fraction, 1 << 24) if exponent == 0 else Fraction(1024 + fraction) * Fraction(2) ** (exponent - 25)
    return math.copysign(float(size), -1.0 if half >> 15 else 1.0)


def check_embedding(rows, cols, payload, tokens, result):
    """Each value is the scale of its block or its opposite, as the bit says. Exact."""
    require(len(result) == len(tokens) * cols, f"embedding: {len(result)} values for {len(tokens)} rows of {cols}")
    stride = len(payload) // rows
    for number, token in enumerate(tokens):
        row = payload[token * stride:(token + 1) * stride]
        for column in range(cols):
            block = row[column // 128 * 18:column // 128 * 18 + 18]
            scale, bit = scale_of(block), block[2 + column % 128 // 8] >> (column % 8) & 1
            same_word("embedding", result[number * cols + column], scale if bit else -scale)
    return Fraction(0)
