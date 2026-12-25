"""position_oracle.py reproduces the recorded fixture and refuses what contradicts it.

The oracle judges the Rust code of the embedding lookup and the rotary positions, so its
own parts are tried here: its exact arithmetic on known values, its second writing on
cases known without it, its exact checks on wrong values that they must refuse, and its
comparison with a fixture altered in one place. No Rust code is run.
"""
import math
import subprocess
import sys
from decimal import localcontext
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import operator_float32 as f32  # noqa: E402
import operator_oracle as first_oracle  # noqa: E402
import position_cases as cases  # noqa: E402
import position_elementary as elementary  # noqa: E402
import position_exact as exact  # noqa: E402
import position_exact_rotary as rotary  # noqa: E402
import position_fractions as fractions  # noqa: E402
import position_mirror as mirror  # noqa: E402
import position_oracle as oracle  # noqa: E402

FIXTURE = SCRIPTS.parent / "fixtures" / "positions" / "rotary_positions.tsv"
RECORDED = FIXTURE.read_text(encoding="utf-8")
# What the oracle measures on its values. docs/POSITIONS.md quotes these figures.
SUMMARY = ("268 lines. Largest distances: angle 0.229, cos 0.500, cos values 116558, ln 0.500, "
           "ln values 130584, magnitude 0.780, rotate 0.586, sin 0.500, sin values 116558, "
           "step between pairs 0.446, table 1.044.")
LN_TWO, SINE_ONE, COSINE_ONE = 0x3F317218, 0x3F576AA4, 0x3F0A5140
STEP, MAGNITUDE = 0x3F4E4BAC, 0x3F91BE9C
PI_50 = "3.14159265358979323846264338327950288419716939937510"
smallest, largest = f32.from_bits(1), f32.from_bits(0x7F7FFFFF)
under_one, one_up = f32.from_bits(0x3F7FFFFF), f32.from_bits(0x3F800001)


def word(value):
    return f32.bits(value)


def refuses(check, *arguments):
    """An exact check must stop the oracle on these values."""
    try:
        check(*arguments)
    except SystemExit as stop:
        return "oracle: " in str(stop)
    return False


def refused_as(function, *arguments):
    try:
        function(*arguments)
    except mirror.Refused as refusal:
        return str(refusal)
    return None


def moved(values, index, words):
    """The same row with one value moved by a number of 32-bit words."""
    result = list(values)
    result[index] = f32.from_bits(word(result[index]) + words)
    return result


# Exact arithmetic. Pi to 50 digits, known without this code; the sine and the cosine of
# a fraction against the processor's, and their squares that add up to 1.
assert str(fractions.pi())[:52] == PI_50
with localcontext() as context:
    context.prec = 200
    two_over_pi = int(2 / fractions.pi() * 2 ** 256)
assert tuple((two_over_pi >> shift) & (2 ** 64 - 1) for shift in (192, 128, 64, 0)) == elementary.TWO_OVER_PI
for angle in (Fraction(1), Fraction(-7, 3), Fraction(355), Fraction(largest), Fraction(smallest)):
    sine, cosine = fractions.exact_sin_cos(angle)
    assert abs(sine * sine + cosine * cosine - 1) < Fraction(1, 10 ** 60), angle
    if angle < 10 ** 6:
        assert abs(float(sine) - math.sin(angle)) < 1e-13 and abs(float(cosine) - math.cos(angle)) < 1e-13
assert fractions.exact_sin_cos(Fraction(0)) == (0, 1)
assert abs(fractions.exact_ln(Fraction(2)) - Fraction(math.log(2.0))) < Fraction(1, 10 ** 15)
assert abs(fractions.exact_power(Fraction(10 ** 6), Fraction(-1, 64)) ** 64 * 10 ** 6 - 1) < Fraction(1, 10 ** 50)
# Rounding to 32 bits on whole numbers: ties to the even float, the subnormal floats, the
# largest float, and the same word as the processor on 2,000 products and sums.
nearest = fractions.nearest_f32
assert nearest(1 + Fraction(1, 2 ** 24)) == 1.0 and nearest(1 + Fraction(3, 2 ** 24)) == 1 + 2 ** -22
assert nearest(Fraction(1, 2 ** 150)) == 0.0 and nearest(Fraction(3, 2 ** 150)) == 2.0 ** -148
assert nearest(Fraction(-1, 3)) == f32.to_f32(-1 / 3) and nearest(Fraction(0)) == 0.0
assert nearest(fractions.OVERFLOW) == math.inf and nearest(-fractions.OVERFLOW) == -math.inf
assert nearest(fractions.OVERFLOW - Fraction(1, 2 ** 30)) == largest
state = 0x9E3779B9
for _ in range(1000):
    pair = []
    for _ in range(2):
        state = (state * 1664525 + 1013904223) % 2 ** 32
        pair.append(f32.from_bits(state % 0xFF000000 if state % 0x7F800000 else 1))
    a, b = (value if abs(value) != math.inf and value == value else 1.5 for value in pair)
    if abs(a * b) != math.inf and a * b != 0.0:
        assert word(nearest(Fraction(a) * Fraction(b))) == word(f32.mul(a, b)), (a, b)
    if a + b != 0.0 and abs(a + b) != math.inf:
        assert word(nearest(Fraction(a) + Fraction(b))) == word(f32.add(a, b)), (a, b)

# The second writing, on values known without it.
assert word(elementary.ln_f32(1.0)) == 0 and word(elementary.ln_f32(2.0)) == LN_TWO
assert elementary.ln_f32(0.0) == elementary.ln_f32(-0.0) == -math.inf
assert math.isnan(elementary.ln_f32(-1.0)) and elementary.ln_f32(math.inf) == math.inf
assert word(elementary.sin_f32(0.0)) == 0 and word(elementary.sin_f32(-0.0)) == 0x80000000
assert elementary.cos_f32(0.0) == elementary.cos_f32(-0.0) == 1.0
assert word(elementary.sin_f32(1.0)) == SINE_ONE and word(elementary.cos_f32(1.0)) == COSINE_ONE
assert word(elementary.sin_f32(-1.0)) == SINE_ONE | 0x80000000
assert all(math.isnan(y) for x in (math.inf, -math.inf, math.nan) for y in elementary.sin_cos_f32(x))
# One, two and three quarter turns: what is left of the nearest float is tiny.
for turns, angle in ((1, math.pi / 2), (2, math.pi), (3, 3 * math.pi / 2), (0, 2 * math.pi)):
    q, left = elementary.quarter_turns(f32.to_f32(angle))
    assert q == turns and abs(left) < 1e-6, (turns, q, left)
model = mirror.plan(*cases.MODEL)
plain = mirror.plan(128, cases.MODEL[1])
assert (word(model.theta_scale), model.freq_scale, model.ramp, word(model.magnitude)) == (STEP, 0.25, (17.0, 34.0), MAGNITUDE)
assert (plain.theta_scale, plain.freq_scale, plain.ramp, plain.magnitude) == (model.theta_scale, 1.0, None, 1.0)
assert mirror.table(model, 0) == [model.magnitude, 0.0] * 64 and mirror.table(plain, 0) == [1.0, 0.0] * 64
widest = mirror.plan(4, 10000.0, mirror.Yarn(f32.from_bits(0x7F7FFFFC), 8192))
assert 9.87 < widest.magnitude < 9.88 and all(math.isfinite(y) for y in mirror.table(widest, 3))
# The magnitude is reached in three steps, w * (1 / w) * w: for a factor of 12 that is
# one word under w = 1 + 0.1 ln 12.
twelve = mirror.plan(8, cases.BASE, mirror.Yarn(12.0, 4096))
direct = f32.add(1.0, f32.mul(mirror.TENTH, elementary.ln_f32(12.0)))
assert (word(direct), word(twelve.magnitude)) == (0x3F9FCE8B, 0x3F9FCE8A)
assert word(f32.add(1.0, f32.mul(mirror.TENTH, elementary.ln_f32(4.0)))) == word(model.magnitude) == MAGNITUDE
# The example of docs/POSITIONS.md: pair 17 at position 32767 is an angle of 835 radians,
# and its stated distance, (3 * 17 + 8) * 2^-24 of it, is 0.003 radian.
example = mirror.angles(model, 32767)[17]
assert 834.9 < example < 835.1 and 0.0029 < example * 59 / 2 ** 24 < 0.0030
# A position is rounded to 32 bits first: 16777217 is not a 32-bit float.
assert mirror.table(model, 16777217) == mirror.table(model, 16777216) != mirror.table(model, 16777218)
# Pairs 0 to 17 keep the full angle, pairs 34 to 63 a quarter of it, the others neither.
for position in (1, 100, 32767):
    full, used = mirror.angles(plain, position), mirror.angles(model, position)
    assert all(word(used[pair]) == word(full[pair]) for pair in range(18)), position
    assert all(word(used[pair]) == word(full[pair] / 4) for pair in range(34, 64)), position
    assert all(full[pair] / 4 < used[pair] < full[pair] for pair in range(18, 34)), position
assert mirror.rotate([3.0, -4.0], [1.0, 0.0]) == [3.0, -4.0] and mirror.rotate([3.0, -4.0], [0.0, 1.0]) == [4.0, 3.0]
assert [word(y) for y in mirror.rotate([-0.0, -4.0], [1.0, 0.0])] == [0, 0xC0800000]
one_block = cases.ONE_BLOCK_ROWS
assert mirror.embedding(5, one_block, [0])[:9] == [1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0]
assert mirror.embedding(5, one_block, [1])[:5] == [2.0, 2.0, 2.0, 2.0, -2.0]
# The smallest 16-bit scale is 2^-24; a scale of -0 gives a row of negative zeros; the
# largest scale is 65504.
assert [word(y) for y in mirror.embedding(5, one_block, [2, 3])[127:129]] == [0xB3800000, 0x80000000]
assert mirror.embedding(5, one_block, [4])[:2] == [65504.0, -65504.0]
# The Rust tests draw the bytes of the wide table the same way and pin the same ones.
drawn = oracle.drawn_bytes(20, 0x3C6EF372)
assert drawn[:4] == bytes([0x8C, 0x2A, 0xB3, 0x70]) and drawn[19] == 0x06
for refusal, function, arguments in [
    ("InvalidShape", mirror.plan, (0, 10000.0)),
    ("InvalidShape", mirror.plan, (3, math.nan, mirror.Yarn(math.nan, 0))),
    ("InvalidFrequency", mirror.plan, (4, 1.0)),
    ("InvalidFrequency", mirror.plan, (4, 0.5)),
    ("InvalidFrequency", mirror.plan, (4, math.inf)),
    ("InvalidFrequency", mirror.plan, (4, math.nan, mirror.Yarn(math.nan, 0))),
    ("InvalidScale", mirror.plan, (4, 10000.0, mirror.Yarn(under_one, 0))),
    ("InvalidScale", mirror.plan, (4, 10000.0, mirror.Yarn(math.inf, 8192))),
    ("InvalidScale", mirror.plan, (4, 10000.0, mirror.Yarn(math.nan, 8192))),
    # For the three largest floats, 1 / (1 / factor) is infinite.
    ("InvalidScale", mirror.plan, (4, 10000.0, mirror.Yarn(largest, 8192))),
    ("InvalidScale", mirror.plan, (4, 10000.0, mirror.Yarn(f32.from_bits(0x7F7FFFFD), 0))),
    ("InvalidShape", mirror.plan, (4, 10000.0, mirror.Yarn(4.0, 0))),
    ("InvalidLength", mirror.rotate, ([], [1.0, 0.0])),
    ("InvalidLength", mirror.rotate, ([1.0, 2.0], [])),
    ("InvalidLength", mirror.rotate, ([1.0, 2.0, 3.0], [1.0, 0.0, 1.0])),
    ("InvalidLength", mirror.rotate, ([math.nan, 2.0, 3.0], [math.nan, 0.0])),
    ("InvalidScale", mirror.rotate, ([1.0, 2.0, 3.0, math.nan], [0.6, 0.8, 1.0, math.inf])),
    ("NonFiniteInput", mirror.rotate, ([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, math.nan], [0.6, 0.8, 1.0, 0.0])),
    # A result that leaves the 32-bit range: the first one of a pair alone, here in the
    # last pair, then the second one alone, where the first one is 0, then the second one
    # alone again after results that fit, in the last pair of the second row.
    ("NonFiniteOutput", mirror.rotate, ([1.0, largest, 1.0, largest], [1.0, 1.0, 1.0, -1.0])),
    ("NonFiniteOutput", mirror.rotate, ([largest, largest], [1.0, 1.0])),
    ("NonFiniteOutput", mirror.rotate, ([1.0, 1.0, 1.0, 1.0, 1.0, largest, 1.0, largest], [1.0, 1.0, 1.0, 1.0])),
    ("InvalidLength", mirror.embedding, (5, one_block, [])),
    ("RowOutOfRange", mirror.embedding, (5, one_block, [0, 4, 5])),
]:
    assert refused_as(function, *arguments) == refusal, (refusal, function.__name__, arguments)


# Among the angles are the 32-bit floats closest to a whole number of quarter turns. A
# float m 2^e that is g away from k quarter turns, with g under pi / 2^26, has m / k
# among the convergents of the continued fraction of (pi / 2) / 2^e, or is a multiple of
# one. Every exponent is searched, with the multiples up to 8: a closer float that needs
# a larger multiple would make its convergent closer still, and the search would find it.
def closest_to_a_quarter_turn():
    with localcontext() as context:
        context.prec = 160
        half_pi = Fraction(fractions.pi()) / 2
    found = set()
    for e in range(-24, 105):
        rest, (h0, h1, k0, k1) = half_pi / Fraction(2) ** e, (0, 1, 1, 0)
        while True:
            whole = rest.numerator // rest.denominator
            h0, h1, k0, k1 = h1, whole * h1 + h0, k1, whole * k1 + k0
            if h1 >= 1 << 24 or rest == whole:
                break
            rest = 1 / (rest - whole)
            for multiple in range(1, 9):
                if h1 and (1 << 23) <= multiple * h1 < (1 << 24):
                    x = Fraction(multiple * h1) * Fraction(2) ** e
                    found.add((abs(x - multiple * k1 * half_pi), word(float(x))))
    return sorted(found)


gaps = closest_to_a_quarter_turn()
assert [bits for _, bits in gaps[:8]] == cases.CLOSEST_TO_A_QUARTER_TURN[:8]
assert 1.6e-9 < gaps[0][0] < 1.7e-9 and 6.9e-9 < gaps[7][0] < 7e-9 < gaps[8][0]
by_word = {bits: float(gap) for gap, bits in gaps}
assert 2.3e-8 < by_word[0x7EBDCDA0] < 2.4e-8 and 4.6e-8 < by_word[0x7F3DCDA0] < 4.7e-8
assert all(f32.from_bits(bits) in cases.ANGLES for bits in cases.CLOSEST_TO_A_QUARTER_TURN)


# There, quarter turns taken away in 64-bit floats give another word for nine of the ten,
# and the check refuses each of the nine. The tenth is a cosine of exactly -1, which any
# way of taking the turns away finds.
def cosine_otherwise(x):
    turns = round(x * 2 / math.pi)
    return f32.to_f32((math.cos, lambda r: -math.sin(r), lambda r: -math.cos(r), math.sin)[turns % 4](x - turns * (math.pi / 2)))


refused = []
for bits in cases.CLOSEST_TO_A_QUARTER_TURN:
    x = f32.from_bits(bits)
    assert exact.check_cos(x, elementary.cos_f32(x)) < 1 and exact.check_sin(x, elementary.sin_f32(x)) < 1
    other = cosine_otherwise(x)
    assert refuses(exact.check_cos, x, other) == (word(other) != word(elementary.cos_f32(x))), hex(bits)
    refused.append(refuses(exact.check_cos, x, other))
assert refused.count(True) == 9 and not refused[3] and elementary.cos_f32(f32.from_bits(0x5123E87F)) == -1.0
assert word(elementary.cos_f32(f32.from_bits(0x6F79BE45))) == 0xB0DDEEA9 and elementary.sin_f32(f32.from_bits(0x6F79BE45)) == 1.0

# Some values are in the fixture because one choice of the definitions decides their
# word, and a complete pass over the 32-bit floats found which. Each is computed here
# the other way, which must give another word.
def ln_otherwise(x, terms=12, one_constant=False, upper_part_first=False):
    m, e = math.frexp(x)
    m, e = m * 2.0, e - 1
    if m > elementary.ROOT_TWO:
        m, e = m * 0.5, e + 1
    s = (m - 1.0) / (m + 1.0)
    z, total = s * s, 0.0
    for n in range(terms, -1, -1):
        total = 1.0 / (2 * n + 1) + z * total
    if one_constant:
        return f32.to_f32(e * float.fromhex("0x1.62e42fefa39efp-1") + 2.0 * s * total)
    if upper_part_first:
        return f32.to_f32((e * elementary.LN2_HIGH + 2.0 * s * total) + e * elementary.LN2_LOW)
    return f32.to_f32(e * elementary.LN2_HIGH + (2.0 * s * total + e * elementary.LN2_LOW))


def parts_otherwise(r, sine_terms=9, cosine_terms=10):
    z, sine, cosine = r * r, 1.0, 1.0
    for n in range(sine_terms, 0, -1):
        sine = 1.0 - z * sine / (2 * n * (2 * n + 1))
    for n in range(cosine_terms, 0, -1):
        cosine = 1.0 - z * cosine / ((2 * n - 1) * 2 * n)
    return word(f32.to_f32(r * sine)), word(f32.to_f32(cosine))


pinned = cases.LN_PINNED
assert [word(x) for x in pinned] == [0x3FA01BE1, 0x3F3506E2, 0x3C413D3A, 0x41178FEB, 0x6F31A8EC]
assert all(x in cases.LN_VALUES for x in pinned) and all(x in cases.ANGLES for x in cases.ANGLES_PINNED)
assert all(word(ln_otherwise(x)) == word(elementary.ln_f32(x)) for x in cases.LN_VALUES if 0.0 < x < math.inf)
same = lambda x, **other: word(ln_otherwise(x, **other)) == word(elementary.ln_f32(x))  # noqa: E731
# A sum stopped at s^11 / 11; ln 2 in one constant; the sum added to the upper part first.
assert [same(x, terms=5) for x in pinned] == [False, False, False, False, True]
assert [same(x, one_constant=True) for x in pinned] == [True, True, False, False, True]
assert [same(x, upper_part_first=True) for x in pinned] == [True, True, False, False, False]
# The sum of the sine stopped at r^13 / 13!, the sum of the cosine at r^14 / 14!.
assert [word(x) for x in cases.ANGLES_PINNED] == [0x401F2100, 0x43E423F5, 0x4ECD11C7]
for x, changed in zip(cases.ANGLES_PINNED, ((True, False), (True, False), (False, True))):
    quarter, r = elementary.quarter_turns(x)
    right = parts_otherwise(r)
    assert right == (word(f32.to_f32(elementary.sine_of_part(r))), word(f32.to_f32(elementary.cosine_of_part(r))))
    shorter = parts_otherwise(r, 6, 7)
    assert (shorter[0] != right[0], shorter[1] != right[1]) == changed, hex(word(x))
    # One term more and the words are the right ones again.
    assert parts_otherwise(r, 7, 8) == right
# The third is one quarter turn in: there the sum of the cosine gives the sine.
assert elementary.quarter_turns(cases.ANGLES_PINNED[2])[0] == 1

# The exact checks accept the right value and refuse a wrong one. The logarithm.
# Exact arithmetic fixes the word: the nearest float. The other float around the exact
# value, under one step away, is refused like any other.
assert exact.check_ln(2.0, f32.from_bits(LN_TWO)) < 0.5
for wrong in (LN_TWO - 1, LN_TWO + 1, LN_TWO - 2):
    assert refuses(exact.check_ln, 2.0, f32.from_bits(wrong)), hex(wrong)
# Three logarithms of the fixture are not the nearest float: the exact value is within a
# billionth of a step of the middle of two floats, and the sum in 64 bits falls on the
# other side. They are listed with their word. There the nearest float is refused, and
# the float on the other side too.
assert exact.LN_NOT_NEAREST == {0x3C413D3A: 0xC08E1590, 0x41178FEB: 0x400FE5E8, 0x6F31A8EC: 0x42845A88}
assert [word(x) for x in pinned[2:]] == list(exact.LN_NOT_NEAREST)
for bits, listed in exact.LN_NOT_NEAREST.items():
    x = f32.from_bits(bits)
    assert word(elementary.ln_f32(x)) == listed, hex(bits)
    assert Fraction(1, 2) < exact.check_ln(x, f32.from_bits(listed)) < Fraction(1, 2) + Fraction(1, 10 ** 9), hex(bits)
    closer = fractions.nearest_f32(fractions.exact_ln(Fraction(x)))
    assert abs(word(closer) - listed) == 1 and refuses(exact.check_ln, x, closer), hex(bits)
    assert refuses(exact.check_ln, x, f32.from_bits(2 * listed - word(closer))), hex(bits)
    # The sum added to the upper part first gives the nearest float for the three, and
    # ln 2 in one constant for the first two.
    assert word(ln_otherwise(x, upper_part_first=True)) == word(closer), hex(bits)
    assert (word(ln_otherwise(x, one_constant=True)) == word(closer)) == (bits != 0x6F31A8EC), hex(bits)
# A value cannot be listed when the definition gives its nearest float: the list would
# hide what it is there to show.
exact.LN_NOT_NEAREST[word(2.0)] = LN_TWO
assert refuses(exact.check_ln, 2.0, f32.from_bits(LN_TWO)) and refuses(exact.check_ln, 2.0, f32.from_bits(LN_TWO - 1))
del exact.LN_NOT_NEAREST[word(2.0)]
assert exact.check_ln(2.0, f32.from_bits(LN_TWO)) < 0.5
# ln 1 is exactly a positive zero: no float next to it, and not the other zero.
assert exact.check_ln(1.0, 0.0) == 0
for wrong in (-0.0, smallest, -smallest, math.nan):
    assert refuses(exact.check_ln, 1.0, wrong), wrong
for x, right, wrongs in ((0.0, -math.inf, (-largest, math.inf, math.nan, 0.0)),
                         (-0.0, -math.inf, (-largest, math.inf)),
                         (math.inf, math.inf, (largest, -math.inf, math.nan)),
                         (-1.0, math.nan, (0.0, -math.inf, 1.0)),
                         (math.nan, math.nan, (0.0, math.inf))):
    assert exact.check_ln(x, right) == 0
    assert all(refuses(exact.check_ln, x, wrong) for wrong in wrongs), x
for x, wrong in ((0.5, -elementary.ln_f32(0.5)), (2.0, 0.0), (2.0, math.inf), (2.0, math.nan), (under_one, 0.0)):
    assert refuses(exact.check_ln, x, wrong), (x, wrong)

# The sine and the cosine: the zeros, the sign, the range, the distance.
assert exact.check_sin(1.0, f32.from_bits(SINE_ONE)) < 0.5 and exact.check_cos(1.0, f32.from_bits(COSINE_ONE)) < 0.5
# The nearest float and no other: one word over, one under, two away.
for moved_by in (1, -1, 2, -2):
    assert refuses(exact.check_sin, 1.0, f32.from_bits(SINE_ONE + moved_by)), moved_by
    assert refuses(exact.check_cos, 1.0, f32.from_bits(COSINE_ONE + moved_by)), moved_by
assert exact.check_sin(0.0, 0.0) == exact.check_sin(-0.0, -0.0) == exact.check_cos(0.0, 1.0) == exact.check_cos(-0.0, 1.0) == 0
assert refuses(exact.check_sin, 0.0, -0.0) and refuses(exact.check_sin, -0.0, 0.0) and refuses(exact.check_sin, 0.0, smallest)
assert refuses(exact.check_cos, 0.0, under_one) and refuses(exact.check_cos, -0.0, one_up)
assert refuses(exact.check_sin, 1.0, -f32.from_bits(SINE_ONE)) and refuses(exact.check_cos, 2.0, -elementary.cos_f32(2.0))
tiny, quarter = f32.to_f32(1e-5), f32.to_f32(math.pi / 2)
assert elementary.cos_f32(tiny) == 1.0 and exact.check_cos(tiny, 1.0) < 0.5
assert refuses(exact.check_cos, tiny, one_up) and refuses(exact.check_sin, quarter, one_up)
# The cosine of 0.00001 is 5e-11 under 1: the float under 1 is 6e-8 under it.
assert refuses(exact.check_cos, tiny, under_one)
assert refuses(exact.check_sin, smallest, 0.0) and refuses(exact.check_cos, quarter, 0.0)
assert refuses(exact.check_cos, quarter, -0.0) and refuses(exact.check_sin, f32.to_f32(math.pi), -0.0)
for x in (math.inf, -math.inf, math.nan):
    assert exact.check_sin(x, math.nan) == exact.check_cos(x, math.nan) == 0
    assert refuses(exact.check_sin, x, 0.0) and refuses(exact.check_cos, x, 1.0), x
assert refuses(exact.check_sin, 1.0, math.nan) and refuses(exact.check_cos, 1.0, math.inf)
# Through the lines of single values and the sweeps: a NaN where a value is expected, a
# zero of the wrong sign, a NaN on a swept value that is not compared exactly.
nan_at = lambda function, bad: (lambda x: math.nan if x == bad else function(x))  # noqa: E731
single, sweep = first_oracle.single_lines, first_oracle.sweep_line
assert refuses(single, "sin", nan_at(elementary.sin_f32, 1.0), exact.check_sin, [0.5, 1.0], {})
assert refuses(single, "cos", abs, exact.check_cos, [-0.0], {}) and refuses(single, "sin", abs, exact.check_sin, [-0.0], {})
assert refuses(single, "ln", lambda x: -0.0, exact.check_ln, [1.0], {})
short = cases.Sweep(0x3F800000, 0x3F800028, 2)
assert "\t21\t" in sweep("cos", elementary.cos_f32, exact.check_cos, short, {})
assert refuses(sweep, "cos", nan_at(elementary.cos_f32, f32.from_bits(0x3F80000A)), exact.check_cos, short, {})
assert (len(single("ln", elementary.ln_f32, exact.check_ln, cases.LN_VALUES, {})),
        len(single("sin", elementary.sin_f32, exact.check_sin, cases.ANGLES, {}))) == (47, 77)

# The plan: each part is required, exactly where the definition fixes it.
head, base, scaling = cases.MODEL
distances = rotary.check_plan(head, base, scaling, model)
assert distances[0] < 0.5 and distances[1] < 0.5 and distances[3] == Fraction(1, 4)
# The step is the float nearest to the exact power, 0.446 step under it: the next float,
# the other one around the power, is refused with the float before and the second after.
for wrong in (STEP + 1, STEP - 1, STEP + 2):
    assert refuses(rotary.check_plan, head, base, scaling, model._replace(theta_scale=f32.from_bits(wrong))), hex(wrong)
assert refuses(rotary.check_plan, head, base, scaling, model._replace(theta_scale=1.0))
assert refuses(rotary.check_plan, head, base, scaling, model._replace(freq_scale=f32.from_bits(0x3E800001)))
for ramp in ((16.0, 34.0), (18.0, 34.0), (17.0, 33.0), (17.0, 35.0), None):
    assert refuses(rotary.check_plan, head, base, scaling, model._replace(ramp=ramp)), ramp
# The magnitude is the word that its three steps give on fractions: one word away is
# refused, though it is inside the 4 steps that the page states.
for wrong in (MAGNITUDE + 1, MAGNITUDE - 1, MAGNITUDE + 3, MAGNITUDE + 5, MAGNITUDE - 5):
    assert refuses(rotary.check_plan, head, base, scaling, model._replace(magnitude=f32.from_bits(wrong))), hex(wrong)
# For a factor of 12 the three steps give one word under w: w itself, the magnitude
# reached in one step, is refused, and the right word is 0.780 step from the exact one.
by_twelve = mirror.Yarn(12.0, 4096)
assert 0.77 < rotary.check_plan(8, cases.BASE, by_twelve, twelve)[1] < 0.79
assert refuses(rotary.check_plan, 8, cases.BASE, by_twelve, twelve._replace(magnitude=direct))
# Without extension, and with a factor of 1, the speed and the magnitude are exactly 1.
assert rotary.check_plan(128, base, None, plain)[1] is None
for wrong in (plain._replace(magnitude=one_up), plain._replace(freq_scale=under_one), plain._replace(ramp=(17.0, 34.0))):
    assert refuses(rotary.check_plan, 128, base, None, wrong), wrong
unit = mirror.plan(8, cases.BASE, mirror.Yarn(1.0, 4096))
assert unit.magnitude == 1.0 and rotary.check_plan(8, cases.BASE, mirror.Yarn(1.0, 4096), unit)[1] == 0
assert refuses(rotary.check_plan, 8, cases.BASE, mirror.Yarn(1.0, 4096), unit._replace(magnitude=one_up))
# A base one word over 1 with a head of 8: the exact power is just under half a step
# from 1, and the step rounds to exactly 1. That word is the right one and is accepted.
# The comparison of words still decides: the float under 1, the other one around the
# power, is refused, and so is the float over 1.
flat = mirror.plan(8, one_up)
assert word(flat.theta_scale) == 0x3F800000
# The Rust test of P03 pins the same words for the table of this plan at position 1.
assert [word(entry) for entry in mirror.table(flat, 1)] == [COSINE_ONE, SINE_ONE] * 4
flat_step, _, flat_power, flat_slower = rotary.check_plan(8, one_up, None, flat)
assert Fraction(499, 1000) < flat_step < Fraction(1, 2) and flat_power < 1
for wrong in (under_one, one_up):
    assert refuses(rotary.check_plan, 8, one_up, None, flat._replace(theta_scale=wrong)), wrong
# With a step of 1 every pair has the angle of the position: its table is checked like
# any other, and a table written with the float under 1 as the step is refused.
for position in (1, 32767):
    used, entries = mirror.angles(flat, position), mirror.table(flat, position)
    assert {word(angle) for angle in used} == {word(f32.to_f32(float(position)))}, position
    worst, share = rotary.check_table(flat, position, used, entries, flat_power, flat_slower)
    assert worst <= Fraction(1, 2) and share < 1, position
    sloped = flat._replace(theta_scale=under_one)
    assert refuses(rotary.check_table, flat, position, mirror.angles(sloped, position), mirror.table(sloped, position),
                   flat_power, flat_slower), position
# A plan whose exact pairs are too close to a whole number is not one this check can judge.
assert refuses(rotary.exact_pair, 8, 1024, 1, float(Fraction(1024) / (2 * Fraction(fractions.pi()))) ** 2)

# A table: every angle and every entry, word for word.
power, slower = distances[2], distances[3]
for position in (0, 1, 32767):
    used, entries = mirror.angles(model, position), mirror.table(model, position)
    worst, share = rotary.check_table(model, position, used, entries, power, slower)
    assert worst < 3 and share < 1, position
    for index in (0, 1, 36, 69, 127):
        assert refuses(rotary.check_table, model, position, used, moved(entries, index, 1), power, slower), (position, index)
    for pair in (0, 17, 18, 34, 63) if position else ():
        assert refuses(rotary.check_table, model, position, moved(used, pair, 1), entries, power, slower), (position, pair)
    assert refuses(rotary.check_table, model, position, used, entries[:-2], power, slower)
    assert refuses(rotary.check_table, model, position, used[:-1], entries, power, slower)
    assert refuses(rotary.check_table, model, position, used, entries[:-1] + [math.nan], power, slower)
# The sines and the cosines that the entries are built from are required too: a second
# writing that is one word off on one sine, with entries that follow it, is refused.
right_turns, used = rotary.sin_cos_f32, mirror.angles(model, 1)


def one_sine_off(angle):
    sine, cosine = right_turns(angle)
    return (f32.from_bits(word(sine) + 1) if angle == used[5] else sine), cosine


def table_with(turns):
    return [entry for sine, cosine in map(turns, used)
            for entry in (f32.mul(cosine, model.magnitude), f32.mul(sine, model.magnitude))]


assert table_with(right_turns) == mirror.table(model, 1) != table_with(one_sine_off)
rotary.sin_cos_f32 = one_sine_off
try:
    assert refuses(rotary.check_table, model, 1, used, table_with(one_sine_off), power, slower)
finally:
    rotary.sin_cos_f32 = right_turns
assert rotary.check_table(model, 1, used, mirror.table(model, 1), power, slower)[0] < 3
# The stated distances are required, not only measured: with a distance of the entries of
# no step at all, then with an allowance of the angles a thousand times smaller, the
# same right table is refused.
stated = rotary.TABLE_STEPS, rotary.STEP
try:
    rotary.TABLE_STEPS = 0
    assert refuses(rotary.check_table, model, 1, used, mirror.table(model, 1), power, slower)
    rotary.TABLE_STEPS, rotary.STEP = stated[0], stated[1] / 1000
    assert refuses(rotary.check_table, model, 1, used, mirror.table(model, 1), power, slower)
finally:
    rotary.TABLE_STEPS, rotary.STEP = stated
assert rotary.check_table(model, 1, used, mirror.table(model, 1), power, slower)[1] < 1
# At position 0 the sine is a positive zero and the cosine the magnitude.
zero_angles, at_zero = mirror.angles(model, 0), mirror.table(model, 0)
assert refuses(rotary.check_table, model, 0, zero_angles, [model.magnitude, -0.0] + at_zero[2:], power, slower)
assert refuses(rotary.check_table, model, 0, zero_angles, [1.0, 0.0] + at_zero[2:], power, slower)
# A table written for another position, or with another plan, is not this one.
assert refuses(rotary.check_table, model, 2, mirror.angles(model, 2), mirror.table(model, 1), power, slower)
assert refuses(rotary.check_table, model, 1, mirror.angles(plain, 1), mirror.table(plain, 1), power, slower)

# A rotation: every word, the sign of a zero included, and no missing or infinite result.
values, entries = [3.0, -4.0, 0.5, 0.25], mirror.table(mirror.plan(4, cases.BASE), 1)
turned = mirror.rotate(values, entries)
assert rotary.check_rotate(values, entries, turned) < 1
for index in range(4):
    assert refuses(rotary.check_rotate, values, entries, moved(turned, index, 1)), index
    assert refuses(rotary.check_rotate, values, entries, moved(turned, index, -1)), index
assert refuses(rotary.check_rotate, values, entries, turned[:3]) and refuses(rotary.check_rotate, values, entries, turned + [0.0])
assert refuses(rotary.check_rotate, values, entries, [math.nan] + turned[1:])
assert refuses(rotary.check_rotate, values, entries, [math.inf] + turned[1:])
# A result out of the 32-bit range, where exact arithmetic gives that same infinity: no
# word differs, and the check refuses it because it is not finite. In the first result
# of a pair alone, then in the second one alone.
assert refuses(rotary.check_rotate, [1.0, largest, 1.0, largest], [1.0, 1.0, 1.0, -1.0], [0.0, math.inf, 2.0, 0.0])
assert refuses(rotary.check_rotate, [largest, largest], [1.0, 1.0], [0.0, math.inf])
for before, table, after, wrong in (([-0.0, -4.0], [1.0, 0.0], [0.0, -4.0], [-0.0, -4.0]),
                                    ([-0.0, 4.0], [1.0, 0.0], [-0.0, 4.0], [0.0, 4.0]),
                                    ([4.0, 3.0], [f32.to_f32(0.6), f32.to_f32(0.8)], [0.0, 5.0], [-0.0, 5.0]),
                                    ([0.0, -0.0], [1.0, 0.0], [0.0, 0.0], [0.0, -0.0]),
                                    ([3.0, -4.0], [0.0, 0.0], [0.0, 0.0], [smallest, 0.0])):
    assert [word(y) for y in mirror.rotate(before, table)] == [word(y) for y in after], before
    assert rotary.check_rotate(before, table, after) < 1 and refuses(rotary.check_rotate, before, table, wrong), before

# An embedding lookup: every value, the sign of a zero included; a table with a scale
# that is not a number cannot be judged.
tokens = [4, 4, 0]
rows = mirror.embedding(5, one_block, tokens)
assert rotary.check_embedding(5, 128, one_block, tokens, rows) == 0
for index in (0, 127, 128, 383):
    assert refuses(rotary.check_embedding, 5, 128, one_block, tokens, rows[:index] + [-rows[index]] + rows[index + 1:]), index
assert refuses(rotary.check_embedding, 5, 128, one_block, tokens, rows[:-1])
assert refuses(rotary.check_embedding, 5, 128, one_block, tokens, moved(rows, 5, 1))
assert refuses(rotary.check_embedding, 5, 128, one_block, [0, 4, 4], rows)
zeros = mirror.embedding(5, one_block, [3])
assert {word(y) for y in zeros} == {0x80000000} and refuses(rotary.check_embedding, 5, 128, one_block, [3], [0.0] + zeros[1:])
assert refuses(rotary.check_embedding, 1, 128, bytes.fromhex("007c") + bytes(16), [0], [math.inf] * 128)

# The committed fixture is what the oracle computes, and its measures are the quoted ones.
lines, measured = oracle.build()
recorded = RECORDED.splitlines()
assert oracle.difference(lines, recorded) is None
assert oracle.summary(lines, measured) == SUMMARY, oracle.summary(lines, measured)
assert "line 6 differs" in oracle.difference(lines, recorded[:5] + ["ln\t00000001\tc2ce8ed1"] + recorded[6:])
# The file has three lines of heading over its 268 lines of results.
assert oracle.difference(lines, recorded[:-1]) == "270 lines, computed 271"
assert oracle.difference(lines, recorded + [recorded[-1]]) == "272 lines, computed 271"
assert oracle.difference(lines, []) == "0 lines, computed 271"
kinds = [line.split("\t")[0] for line in recorded[3:]]
assert {kind: kinds.count(kind) for kind in dict.fromkeys(kinds)} == {
    "ln": 47, "ln_sweep": 1, "sin": 77, "sin_sweep": 3, "cos": 77, "cos_sweep": 3, "table": 38, "pairs": 2,
    "rotate": 6, "rotate_with": 10, "embedding": 4}


def run(*arguments):
    return subprocess.run([sys.executable, str(SCRIPTS / "position_oracle.py"), *map(str, arguments)],
                          capture_output=True, text=True)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    assert run().returncode != 0
    # --check and --write together would overwrite the file that is checked.
    copy, other = work / "copy.tsv", work / "other.tsv"
    copy.write_text(RECORDED, encoding="utf-8")
    both = run("--check", copy, "--write", other)
    assert both.returncode != 0 and "not allowed with" in both.stderr, both
    assert copy.read_text(encoding="utf-8") == RECORDED and not other.exists()
    # A file that is too long to be a fixture is refused before anything is computed.
    copy.write_bytes(b"#" * (oracle.LONGEST_FILE + 1))
    long = run("--check", copy)
    assert long.returncode != 0 and "longer than" in long.stderr, long
    # One altered word, through the command line: refused, and the line is named.
    assert RECORDED.count("3f1d7e04,3f754797,3f91b27f") == 1
    copy.write_text(RECORDED.replace("3f1d7e04,3f754797,3f91b27f", "3f1d7e04,3f754797,3f91b27e"), encoding="utf-8")
    altered = run("--check", copy)
    assert altered.returncode != 0 and "line 224 differs" in altered.stderr, altered
    assert "matches" not in altered.stdout

print("Position oracle: its arithmetic, its exact checks and its comparison refuse what is wrong.")
