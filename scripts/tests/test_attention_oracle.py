"""attention_oracle.py reproduces the recorded fixture and refuses what contradicts it.

The oracle judges the Rust code of the grouped-query attention, so its own parts are
tried here: its 64-bit arithmetic on whole numbers, its second writing on cases known
without it, its exact checks on wrong values that they must refuse, a second writing
with a fault that it must stop, and its comparison with a fixture altered in one place.
No Rust code is run.
"""
import math
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import attention_cases as cases  # noqa: E402
import attention_exact as exact  # noqa: E402
import attention_mirror as mirror  # noqa: E402
import attention_oracle as oracle  # noqa: E402
import operator_mirror  # noqa: E402
import position_mirror  # noqa: E402
import operator_float32 as f32  # noqa: E402
from operator_cases import EPSILON, Drawn  # noqa: E402
from operator_oracle import values_of  # noqa: E402
from position_cases import Yarn  # noqa: E402
from operator_fractions import exact_sqrt, steps  # noqa: E402
from position_fractions import nearest_f32  # noqa: E402

FIXTURE = SCRIPTS.parent / "fixtures" / "attention" / "grouped_attention.tsv"
RECORDED = FIXTURE.read_text(encoding="utf-8")
# What the oracle measures on its values. docs/ATTENTION.md quotes these figures.
SUMMARY = ("54 lines. Largest distances: mix 0.601, rms_norm 2.399, rotate 0.632, scale 0.792, "
           "score 0.415, softmax 0.659.")
MODEL_SCALE, THIRD, SEVENTH = 0x3DB504F3, 0x3EAAAAAB, 0x3E124925
smallest, largest = f32.from_bits(1), f32.from_bits(0x7F7FFFFF)
under_one, one_up = f32.from_bits(0x3F7FFFFF), f32.from_bits(0x3F800001)
big = 2.0 ** 64


def word(value):
    return f32.bits(value)


def words(values):
    return [word(value) for value in values]


def wide_word(value):
    return struct.unpack("<Q", struct.pack("<d", value))[0]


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


def moved(values, index, by):
    """The same row with one value moved by a number of 32-bit words."""
    result = list(values)
    result[index] = f32.from_bits(word(result[index]) + by)
    return result


def case(table, name):
    return next(entry for entry in table if entry[0] == name)


# The cases that do not have the shape of the pinned model: their exact checks are quick.
SMALL_SHARES = tuple(entry for entry in cases.SHARES if not entry[0].startswith("model"))
SMALL_ATTEND = tuple(entry for entry in cases.ATTEND if not entry[0].startswith("model"))
assert (len(SMALL_SHARES), len(cases.SHARES), len(SMALL_ATTEND), len(cases.ATTEND)) == (18, 21, 16, 18)


# Rounding to 64 bits on whole numbers: ties to the even float, the subnormal floats, and
# the same word as the processor on 2,000 sums and quotients.
nearest = exact.nearest_wide
assert nearest(1 + Fraction(1, 2 ** 53)) == 1.0 and nearest(1 + Fraction(3, 2 ** 53)) == 1 + 2 ** -51
assert nearest(Fraction(1, 2 ** 1075)) == 0.0 and nearest(Fraction(3, 2 ** 1075)) == 2.0 ** -1073
assert nearest(Fraction(-1, 3)) == -1 / 3 and wide_word(nearest(Fraction(0))) == 0
# Under 2^-1022 the step no longer shrinks, and the rounding is still made once: a value
# just over the middle of two such floats goes up, where a rounding to 53 digits first
# would fall on the middle and go to the even one.
assert nearest(Fraction(5, 2 ** 1075) + Fraction(1, 2 ** 1200)) == 3 * 2.0 ** -1074
assert nearest(Fraction(5, 2 ** 1075)) == 2 * 2.0 ** -1074 == nearest(Fraction(5, 2 ** 1075) - Fraction(1, 2 ** 1200))
state = 0x9E3779B9
for _ in range(1000):
    pair = []
    for _ in range(2):
        state = (state * 1664525 + 1013904223) % 2 ** 32
        pair.append(f32.from_bits(state % 0x7F000000 + 1) * (-1.0 if state & 1 << 31 else 1.0))
    a, b = pair
    if a + b != 0.0:
        assert wide_word(nearest(Fraction(a) + Fraction(b))) == wide_word(a + b), (a, b)
    assert wide_word(nearest(Fraction(a) / Fraction(b))) == wide_word(a / b), (a, b)
# A 64-bit sum in order: it keeps a 1 beside 2^24, loses it beside 2^60, and a sum that
# is zero is a positive zero.
assert exact.wide_sum([2.0 ** 24, 1.0, -(2.0 ** 24)]) == 1.0
assert exact.wide_sum([2.0 ** 60, 1.0, -(2.0 ** 60)]) == 0.0
assert wide_word(exact.wide_sum([])) == wide_word(exact.wide_sum([-0.0])) == wide_word(exact.wide_sum([3.0, -3.0])) == 0
# The sum of products on fractions is the word of the processor on 300 rows.
for length in (1, 2, 3, 7, 128) * 60:
    rows = []
    for _ in range(2 * length):
        state = (state * 1664525 + 1013904223) % 2 ** 32
        rows.append(f32.from_bits(0x3C000000 + state % 0x08000000) * (-1.0 if state & 1 << 31 else 1.0))
    again, used = exact.dot_again("row", rows[:length], rows[length:])
    assert word(again) == word(mirror.dot(rows[:length], rows[length:])) and used <= 1

# The second writing, on values known without it. The scale: 4^k gives 2^-k, and the
# model's is 2^-3.5 within one 32-bit step.
for head, scale in ((1, 1.0), (4, 0.5), (16, 0.25), (64, 0.125), (256, 0.0625)):
    assert mirror.plan(1, 1, head).scale == mirror.plan(6, 3, head).scale == scale
assert word(mirror.plan(16, 8, 128).scale) == MODEL_SCALE
assert abs(mirror.plan(16, 8, 128).scale - 2 ** -3.5) < 2 ** -27
# Heads are shared in order.
assert [mirror.group_of(mirror.plan(16, 8, 1), head) for head in (0, 1, 2, 13, 14, 15)] == [0, 0, 1, 6, 7, 7]
assert [mirror.group_of(mirror.plan(6, 3, 1), head) for head in range(6)] == [0, 0, 1, 1, 2, 2]
assert [mirror.group_of(mirror.plan(4, 1, 1), head) for head in range(4)] == [0] * 4
assert [mirror.group_of(mirror.plan(4, 4, 1), head) for head in range(4)] == [0, 1, 2, 3]
for shape in (mirror.plan(16, 8, 128), mirror.plan(6, 3, 5), mirror.plan(4, 1, 2), mirror.plan(3, 3, 1)):
    assert all(mirror.group_of(shape, head) == exact.group_of(shape, head) for head in range(shape.heads))
# A sum of products: 64 bits wide, in order.
assert mirror.dot([4096.0, 1.0, -4096.0], [4096.0, 1.0, 4096.0]) == 1.0
assert mirror.dot([2.0 ** 30, 1.0, -(2.0 ** 30)], [2.0 ** 30, 1.0, 2.0 ** 30]) == 0.0
assert mirror.dot([3.0, -4.0], [0.5, 0.25]) == 0.5 and word(mirror.dot([], [])) == 0
# Shares: one token, equal scores, and scores of 0, 1 and 2 against 64-bit exponentials.
one = mirror.plan(1, 1, 2)
assert mirror.shares(one, 0, [3.0, -4.0], [0.5, 0.25]) == [1.0]
assert words(mirror.shares(one, 0, [1.0, 2.0], [0.5, -1.0] * 3)) == [THIRD] * 3
assert words(mirror.shares(one, 0, [1.0, 2.0], [0.5, -1.0] * 7)) == [SEVENTH] * 7
assert words(mirror.shares(one, 0, [16.0, 0.0], [8.0, 1.0, -8.0, 1.0])) == [0x3F800000, 0]
# The inverse of the sum of the exponentials is rounded to 64 bits, then to 32 bits. For
# these three scores the 64-bit inverse is exactly halfway between two 32-bit floats and
# goes to the even one; the exact inverse is over the middle, and one rounding would
# give the other float.
name, *shape_of, head, queries, keys = case(cases.SHARES, "inverse_of_the_sum_rounded_twice")
assert words(keys) == [0, 0xBF012CB6, 0xC17B68F1] and mirror.plan(*shape_of).scale == 1.0
powers = [operator_mirror.exp_f32(key) for key in keys]
total = powers[0] + powers[1] + powers[2]
assert powers[0] == 1.0 and wide_word(total) == 0x3FF9A8FA183EDF80
assert wide_word(1.0 / total) & 0x1FFFFFFF == 0x10000000 and 1 / Fraction(total) > Fraction(1.0 / total)
assert word(f32.to_f32(1.0 / total)) == 0x3F1FA01E and word(nearest_f32(1 / Fraction(total))) == 0x3F1FA01F
assert words(mirror.shares(mirror.plan(*shape_of), head, queries, keys)) == [0x3F1FA01E, 0x3EC0BFBF, 0x33C8C1C7]
name, *shape_of, head, queries, keys = case(cases.SHARES, "scores_0_1_2")
powers = [math.exp(score - 2.0) for score in (0.0, 1.0, 2.0)]
for share, power in zip(mirror.shares(mirror.plan(*shape_of), head, queries, keys), powers):
    assert abs(share - power / sum(powers)) < 1e-7


def attend_otherwise(heads, kv_heads, head, queries, keys, values):
    """The attention in 64-bit floats with the functions of Python: group by group."""
    width, result = kv_heads * head, [None] * (heads * head)
    tokens = [(keys[at:at + width], values[at:at + width]) for at in range(0, len(keys), width)]
    for group in range(kv_heads):
        for member in range(heads // kv_heads):
            query = queries[(group * (heads // kv_heads) + member) * head:][:head]
            scores = [math.fsum(k * q for k, q in zip(key[group * head:], query)) / math.sqrt(head)
                      for key, _ in tokens]
            powers = [math.exp(score - max(scores)) for score in scores]
            for index in range(head):
                mixed = math.fsum(power * value[group * head + index] for power, (_, value) in zip(powers, tokens))
                result[(group * (heads // kv_heads) + member) * head + index] = mixed / math.fsum(powers)
    return result


# The whole operator against that other writing: every case that is not at an edge of
# the 32-bit range, within 3e-6 of the largest value mixed.
compared = 0
for name, heads, kv_heads, head, queries, keys, values in cases.ATTEND:
    if "largest" in name or "smallest" in name or name.startswith("mix_"):
        continue
    q, k, v = values_of(queries), values_of(keys), values_of(values)
    ours = mirror.attend(mirror.plan(heads, kv_heads, head), q, k, v)
    theirs = attend_otherwise(heads, kv_heads, head, q, k, v)
    bound = 3e-6 * max(abs(value) for value in v)
    assert len(ours) == len(theirs) and all(abs(a - b) <= bound for a, b in zip(ours, theirs)), name
    compared += len(ours)
assert compared == 4146
# By hand: one token gives its values, a negative zero comes back positive, two equal
# shares give the mean, and a share of 1 gives the values of its token.
assert mirror.attend(mirror.plan(2, 1, 2), [1.0, 2.0, 3.0, 4.0], [5.0, 6.0], [7.0, -8.0]) == [7.0, -8.0] * 2
assert words(mirror.attend(one, [1.0, 1.0], [1.0, 1.0], [-0.0, 0.0])) == [0, 0]
assert mirror.attend(one, [0.0, 0.0], [1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 4.0]) == [2.0, 3.0]
assert mirror.attend(one, [16.0, 0.0], [-8.0, 1.0, 8.0, 1.0], [1.0, 2.0, -3.0, 0.5]) == [-3.0, 0.5]


def shares_with_a_mask(shape, head, queries, keys, visible):
    """The shares of one head as the reference runtime computes them: every token of the
    cache is read, and minus infinity is added to the scaled score of each token past the
    visible ones before the softmax."""
    first, width = mirror.group_of(shape, head) * shape.head, shape.kv_heads * shape.head
    query = queries[head * shape.head:(head + 1) * shape.head]
    scores = [f32.mul(mirror.dot(keys[at + first:at + first + shape.head], query), shape.scale)
              for at in range(0, len(keys), width)]
    scores = [score + (0.0 if token < visible else -math.inf) for token, score in enumerate(scores)]
    powers = [operator_mirror.exp_f32(f32.sub(score, max(scores))) for score in scores]
    total = 0.0
    for power in powers:
        total += power
    scale = f32.to_f32(1.0 / total)
    return [f32.mul(power, scale) for power in powers]


def attend_with_a_mask(shape, queries, keys, values, visible):
    """The attention with those shares. A hidden token must have a share of exactly zero."""
    width, result = shape.kv_heads * shape.head, []
    rows = [values[at:at + width] for at in range(0, len(values), width)]
    for head in range(shape.heads):
        first = mirror.group_of(shape, head) * shape.head
        taken = shares_with_a_mask(shape, head, queries, keys, visible)
        assert words(taken[visible:]) == [0] * (len(rows) - visible)
        result += [mirror.dot([value[first + index] for value in rows], taken) for index in range(shape.head)]
    return result


# The mask of the reference runtime gives the words of the visible rows alone: a masked
# token has a share of exactly zero and adds a zero to each sum.
masked = 0
for name, visibles in (("two_kv_heads", (1, 2, 3)), ("three_values_per_head", (1, 2, 3, 4)),
                       ("largest_values_of_both_signs", (1, 2, 3)), ("values_under_the_smallest_normal", (1, 2)),
                       ("model_9_tokens", (1, 5, 9))):
    _, heads, kv_heads, head, queries, keys, values = case(cases.ATTEND, name)
    shape, width = mirror.plan(heads, kv_heads, head), kv_heads * head
    q, k, v = values_of(queries), values_of(keys), values_of(values)
    for visible in visibles:
        alone = mirror.attend(shape, q, k[:visible * width], v[:visible * width])
        assert words(attend_with_a_mask(shape, q, k, v, visible)) == words(alone), (name, visible)
        masked += len(alone)
assert masked == 3 * 8 + 4 * 18 + 3 * 1 + 2 * 2 + 3 * 2048
# Review of pull request 18. The exponentials are added one by one, as the second
# writing and the crate add them; sum() adds another way from Python 3.12 on. With these
# five keys the two sums differ, and the first share with them: the mask must still
# give the word of the visible rows, 3f1fa01f.
five = [f32.from_bits(bits) for bits in (0x00000000, 0xBF012CB6, 0xC17B68F2, 0xC1F230D8, 0xC1F2373E)]
kept, one_value = [1.0, 0.0, 0.0, 0.0, 0.0], mirror.plan(1, 1, 1)
alone = mirror.attend(one_value, [1.0], five, kept)
exact.check_attend(one_value, [1.0], five, kept, alone)
assert words(alone) == [0x3F1FA01F]
assert words(attend_with_a_mask(one_value, [1.0], five, kept, 5)) == [0x3F1FA01F]
# The same on every Python. sum() adds one by one before Python 3.12, so the line above
# would not see it come back there. Under a sum() that keeps what each addition loses,
# whatever the Python, the writing with the mask gives the same word: it does not call it.
assert math.fsum([1.0, 1e100, 1.0, -1e100]) == 2.0 and 1.0 + 1e100 + 1.0 - 1e100 == 0.0
sum = math.fsum  # noqa: A001
assert words(attend_with_a_mask(one_value, [1.0], five, kept, 5)) == [0x3F1FA01F]
del sum
# The words are the same only if every score is finite before the mask. Two finite values
# whose product leaves the 32-bit range give a hidden token a score of plus infinity. With
# minus infinity added it is not a number, and neither is any share of the writing with
# the mask, where the visible token alone takes a share of exactly 1.
hidden = f32.mul(mirror.dot([largest], [largest]), one_value.scale)
assert hidden == math.inf and math.isnan(hidden + -math.inf) and -math.inf + -math.inf == -math.inf
both = shares_with_a_mask(one_value, 0, [largest], [1.0, largest], 1)
assert len(both) == 2 and all(math.isnan(share) for share in both)
assert mirror.shares(one_value, 0, [largest], [1.0]) == [1.0]
# A hidden score that is finite, however large, leaves that share of 1 and takes exactly 0.
assert words(shares_with_a_mask(one_value, 0, [1.0], [1.0, largest], 1)) == [0x3F800000, 0]

# What the second writing refuses, the bad value after valid ones, each part alone.
four = mirror.plan(4, 2, 2)
Q, K, V = [1.0] * 8, [0.5] * 12, [2.0] * 12
single, two = mirror.plan(1, 1, 1), mirror.plan(2, 1, 2)
for refusal, function, arguments in [
    ("InvalidShape", mirror.plan, (0, 1, 1)), ("InvalidShape", mirror.plan, (2, 0, 2)),
    ("InvalidShape", mirror.plan, (2, 1, 0)), ("InvalidShape", mirror.plan, (3, 2, 2)),
    ("InvalidShape", mirror.plan, (2, 4, 2)),
    # A head that is not one, before the lengths and the values.
    ("RowOutOfRange", mirror.shares, (four, 4, Q, K)), ("RowOutOfRange", mirror.shares, (four, 4, Q[:7], K)),
    ("RowOutOfRange", mirror.shares, (four, 5, Q[:7] + [math.nan], K)),
    ("InvalidLength", mirror.shares, (four, 3, Q[:7], K)), ("InvalidLength", mirror.shares, (four, 3, Q + [1.0], K)),
    ("InvalidLength", mirror.shares, (four, 3, Q, [])), ("InvalidLength", mirror.shares, (four, 3, Q, K[:11])),
    ("InvalidLength", mirror.attend, (four, Q[:7], K, V)), ("InvalidLength", mirror.attend, (four, Q, [], [])),
    ("InvalidLength", mirror.attend, (four, Q, K[:11], V[:11])),
    ("InvalidLength", mirror.attend, (four, Q, K, V[:8])), ("InvalidLength", mirror.attend, (four, Q, K[:8], V)),
    # The lengths before the values.
    ("InvalidLength", mirror.shares, (four, 3, Q[:7] + [math.nan], [])),
    ("InvalidLength", mirror.attend, (four, Q[:7] + [math.nan], [], [])),
    ("InvalidLength", mirror.attend, (four, Q, K, V[:7] + [math.nan])),
    # A value that is not a number, the last of its row, also in a head that is not read.
    *((("NonFiniteInput", mirror.shares, (four, 0, Q[:7] + [bad], K)),
       ("NonFiniteInput", mirror.shares, (four, 0, Q, K[:11] + [bad])),
       ("NonFiniteInput", mirror.attend, (four, Q[:7] + [bad], K, V)),
       ("NonFiniteInput", mirror.attend, (four, Q, K[:11] + [bad], V)),
       ("NonFiniteInput", mirror.attend, (four, Q, K, V[:11] + [bad])))[index]
      for bad in (math.nan, math.inf, -math.inf) for index in range(5)),
    # A score out of the 32-bit range in the last token: an infinite product, two of
    # opposite signs, a sum that is too large.
    ("NonFiniteOutput", mirror.shares, (one, 0, [big, 0.0], [1.0, 1.0, big, 0.0])),
    ("NonFiniteOutput", mirror.shares, (one, 0, [big, big], [1.0, 1.0, big, -big])),
    ("NonFiniteOutput", mirror.shares, (one, 0, [big / 2, big / 2], [1.0, 1.0, big, big])),
    ("NonFiniteOutput", mirror.attend, (one, [big / 2, big / 2], [1.0, 1.0, big, big], [1.0] * 4)),
    # A result out of the range: shares that add up to a little more than 1; then the
    # same in the last value of the last head only.
    ("NonFiniteOutput", mirror.attend, (single, [1.0], [0.0234375, 0.0], [largest, largest])),
    ("NonFiniteOutput", mirror.attend, (two, [0.0, 0.0, 1.0, 0.0], [0.015625, 0.0, 0.0, 0.0],
                                        [1.0, largest, 1.0, largest])),
]:
    assert refused_as(function, *arguments) == refusal, (refusal, arguments)
assert mirror.attend(one, [0.0, 0.0], [0.015625, 0.0, 0.0, 0.0], [1.0, largest, 1.0, largest]) == [1.0, largest]
assert words(mirror.shares(single, 0, [1.0], [0.0234375, 0.0])) == [0x3F017FFC, 0x3EFD000A]

# The exact check of the scale refuses a neighbouring word, for every recorded head.
for head in cases.HEADS:
    shape = mirror.plan(2, 1, head)
    assert head == 17236289 or exact.check_scale(shape) <= exact.SCALE_STEPS
    for by in (1, -1, 2):
        assert refuses(exact.check_scale, shape._replace(scale=f32.from_bits(word(shape.scale) + by))), head
# Past 16,777,216 values the size of a head is rounded to 32 bits first, and no
# distance is stated: the right scale of a head of 17,236,289 values is 1.817 steps away
# and is accepted. Its word is still required: the neighbouring words are refused.
far = mirror.plan(1, 1, 17236289)
assert word(far.scale) == 0x397C915F and exact.check_scale(far) is None
assert 1.817 < steps(far.scale, 1 / exact_sqrt(Fraction(17236289))) < 1.818 > exact.SCALE_STEPS
assert refuses(exact.check_scale, far._replace(scale=f32.from_bits(word(far.scale) + 1)))
assert refuses(exact.check_scale, far._replace(scale=f32.from_bits(word(far.scale) - 1)))
# Review of pull request 18. The size of a head is rounded to 32 bits once. Through a
# 64-bit float it is rounded twice: 2^53 + 2^29 + 1 falls to 2^53 + 2^29, a tie that
# then falls to 2^53, where one rounding gives 2^53 + 2^30 and the scale 323504f2.
twice = mirror.plan(1, 1, 2 ** 53 + 2 ** 29 + 1)
assert word(twice.scale) == 0x323504F2 and exact.check_scale(twice) is None
# Each part of that rounding. The sizes 2^53, 2^53 + 2^30 and 2^53 + 2^31 are neighbouring
# 32-bit floats and have three scales. Half way between two of them a size falls to the
# one whose last bit is zero, under it or over it; one value less or more decides. So does
# the largest size of a 64-bit machine. Three of these heads get another word when the
# size is rounded twice: the test tells the two ways apart, in both directions.
other_twice = (2 ** 53 + 2 ** 29 + 1, 2 ** 53 + 3 * 2 ** 29 - 1, 2 ** 64 - 2 ** 39 - 1)
for head, scale in ((2 ** 53, 0x323504F3), (2 ** 53 + 2 ** 29 - 1, 0x323504F3), (2 ** 53 + 2 ** 29, 0x323504F3),
                    (2 ** 53 + 2 ** 29 + 1, 0x323504F2), (2 ** 53 + 2 ** 30, 0x323504F2),
                    (2 ** 53 + 3 * 2 ** 29 - 1, 0x323504F2), (2 ** 53 + 3 * 2 ** 29, 0x323504F1),
                    (2 ** 53 + 2 ** 31, 0x323504F1), (2 ** 64 - 2 ** 39 - 1, 0x2F800001), (2 ** 64 - 1, 0x2F800000)):
    shape = mirror.plan(1, 1, head)
    assert word(shape.scale) == scale and exact.check_scale(shape) is None, head
    for by in (1, -1):
        assert refuses(exact.check_scale, shape._replace(scale=f32.from_bits(scale + by))), head
    rounded_twice = f32.div(1.0, operator_mirror.sqrt_f32(f32.to_f32(float(head))))
    assert (word(rounded_twice) != scale) == (head in other_twice), head
# And around a tie for every count of bits that a size past 2^24 can have on a 64-bit
# machine: the exact check, which rounds the size on fractions, accepts each scale.
swept = 0
for count in range(25, 65):
    step = 1 << (count - 24)
    for low in (1 << 23, (1 << 23) + 1, (1 << 24) - 2, (1 << 24) - 1):
        for head in (low * step + step // 2 + by for by in (-1, 0, 1)):
            assert (exact.check_scale(mirror.plan(1, 1, head)) is None) == (head > 2 ** 24), head
            swept += 1
assert swept == 480
# Its stated distance is enforced too: with none allowed, only an exact scale passes.
stated = exact.SCALE_STEPS
try:
    exact.SCALE_STEPS = 0
    assert exact.check_scale(mirror.plan(1, 1, 16)) == 0 and refuses(exact.check_scale, mirror.plan(1, 1, 128))
    # The distance is required up to 16,777,216 values and not past them.
    assert refuses(exact.check_scale, mirror.plan(1, 1, 16777215))
    assert exact.check_scale(mirror.plan(1, 1, 16777216)) == 0 and exact.check_scale(mirror.plan(1, 1, 16777217)) is None
finally:
    exact.SCALE_STEPS = stated

# The root is checked on whole numbers, apart from the fractions that give it: a root one
# word over, in the second writing and in the fractions alike, gives a scale that the
# rest of the check would accept.
right_root, right_exact_root = mirror.sqrt_f32, exact.exact_sqrt
try:
    mirror.sqrt_f32 = lambda x: f32.from_bits(word(right_root(x)) + 1)
    exact.exact_sqrt = lambda x: Fraction(mirror.sqrt_f32(float(x)))
    wrong = mirror.plan(1, 1, 128)
    assert word(wrong.scale) != MODEL_SCALE and refuses(exact.check_scale, wrong)
    root_check = exact.check_sqrt
    try:
        exact.check_sqrt = lambda size, root: None
        exact.check_scale(wrong)
    finally:
        exact.check_sqrt = root_check
finally:
    mirror.sqrt_f32, exact.exact_sqrt = right_root, right_exact_root

# The stated distance of a sum of products: 3 * 2^-24 of the sizes, which is 1.5 steps
# of the sum 2; then the smallest steps, for products that lose their digits.
ones = ([1.0, 1.0], [1.0, 1.0])
assert exact.allowance_used("sum", 2.0, *ones) == 0
close = Fraction(1, 10 ** 30)
assert Fraction(2, 3) - close < exact.allowance_used("sum", f32.from_bits(0x40000001), *ones) < Fraction(2, 3)
assert 1 - close < exact.allowance_used("sum", f32.from_bits(0x3FFFFFFD), *ones) < 1
for wrong in (0x40000002, 0x3FFFFFFC, 0x40400000, 0):
    assert refuses(exact.allowance_used, "sum", f32.from_bits(wrong), *ones), wrong
tiny = ([smallest], [0.5])
assert exact.dot_again("sum", *tiny)[0] == 0.0 and exact.allowance_used("sum", smallest, *tiny) < 1
assert refuses(exact.allowance_used, "sum", 3 * smallest, *tiny)
assert refuses(exact.allowance_used, "sum", -2 * smallest, *tiny)
floor = exact.SMALLEST_STEP
try:
    # Without the smallest steps, the right word of a product under them is refused.
    exact.SMALLEST_STEP = Fraction(0)
    assert refuses(exact.dot_again, "sum", *tiny)
finally:
    exact.SMALLEST_STEP = floor
# Rows that have no result: an infinite product, a sum past the largest float.
assert refuses(exact.dot_again, "sum", [1.0, big], [1.0, big])
assert refuses(exact.dot_again, "sum", [big / 2, big / 2], [big, big])
assert exact.dot_again("sum", [largest, largest], [0.5, 0.5])[0] == largest

# The exact check of the shares: every case passes; a share moved by one word, shares
# in another order, the shares of another head, a share too few or too many are refused.
for name, heads, kv_heads, head, index, queries, keys in SMALL_SHARES:
    shape, q, k = mirror.plan(heads, kv_heads, head), values_of(queries), values_of(keys)
    right = mirror.shares(shape, index, q, k)
    exact.check_shares(shape, index, q, k, right)
    for at in range(len(right)):
        for by in (1, -1):
            if 0 < word(right[at]) + by <= 0x3F800000 or (by == 1 and word(right[at]) == 0):
                assert refuses(exact.check_shares, shape, index, q, k, moved(right, at, by)), (name, at, by)
    assert refuses(exact.check_shares, shape, index, q, k, right[:-1]), name
    assert refuses(exact.check_shares, shape, index, q, k, right + right[-1:]), name
    if len(set(words(right))) > 1:
        assert refuses(exact.check_shares, shape, index, q, k, right[::-1]), name
# One visible token takes exactly 1: its two neighbours are refused.
assert refuses(exact.check_shares, one, 0, [3.0, -4.0], [0.5, 0.25], [under_one])
assert refuses(exact.check_shares, one, 0, [3.0, -4.0], [0.5, 0.25], [one_up])
# Heads 0 and 1 read the first head of keys, heads 2 and 3 the second.
_, _, _, _, _, queries, keys = case(cases.SHARES, "two_kv_heads_head_0")
taken = [mirror.shares(four, head, queries, keys) for head in range(4)]
assert words(taken[0]) == words(taken[1]) != words(taken[2]) == words(taken[3])
for head, other in ((0, 2), (1, 3), (2, 1), (3, 0)):
    exact.check_shares(four, head, queries, keys, taken[head])
    assert refuses(exact.check_shares, four, head, queries, keys, taken[other])
# A score that has no result is refused whatever the shares.
assert refuses(exact.check_shares, one, 0, [big, 0.0], [big, 0.0], [1.0])

# Where a mixed value lies: the smallest and the largest value mixed are accepted, and
# 5 steps of 2^-21 of the largest in size past them; one more step is refused.
exact.check_range("value", [3.0, 5.0], 3.0), exact.check_range("value", [3.0, 5.0], 5.0)
exact.check_range("value", [3.0, 5.0], f32.from_bits(word(5.0) + 5))
exact.check_range("value", [3.0, 5.0], f32.from_bits(word(3.0) - 10))
assert refuses(exact.check_range, "value", [3.0, 5.0], f32.from_bits(word(5.0) + 6))
assert refuses(exact.check_range, "value", [3.0, 5.0], f32.from_bits(word(3.0) - 11))
assert refuses(exact.check_range, "value", [-5.0, -3.0], f32.from_bits(word(-3.0) - 11))
assert refuses(exact.check_range, "value", [-5.0, -3.0], f32.from_bits(word(-5.0) + 6))
# Values of zero: the slack is one smallest step per value and one more.
exact.check_range("value", [0.0, 0.0], 0.0), exact.check_range("value", [smallest], 3 * smallest)
exact.check_range("value", [0.0, 0.0], 3 * smallest), exact.check_range("value", [0.0, 0.0], -3 * smallest)
assert refuses(exact.check_range, "value", [0.0, 0.0], 4 * smallest)
assert refuses(exact.check_range, "value", [0.0, 0.0], -4 * smallest)
exact.check_range("value", [largest, largest], largest), exact.check_range("value", [-largest, largest], 0.0)
# One mixed value: its word is required before its place.
assert exact.check_mixed("value", [3.0, 5.0], [0.5, 0.5], 4.0) == 0
assert refuses(exact.check_mixed, "value", [3.0, 5.0], [0.5, 0.5], f32.from_bits(word(4.0) + 1))
assert refuses(exact.check_mixed, "value", [3.0, 5.0], [0.5, 0.5], f32.from_bits(word(4.0) - 1))
# Its place is looked at too. Two shares that add up to 1 + 2^-24 give 1.5 twice a
# result one word over 1.5: the right word, accepted with the stated slack, refused
# without it.
over = [f32.from_bits(0x3F017FFC), f32.from_bits(0x3EFD000A)]
assert word(mirror.dot([1.5, 1.5], over)) == word(1.5) + 1
exact.check_mixed("value", [1.5, 1.5], over, f32.from_bits(word(1.5) + 1))
slack = exact.RANGE_SHARE
try:
    exact.RANGE_SHARE = Fraction(0)
    assert refuses(exact.check_mixed, "value", [1.5, 1.5], over, f32.from_bits(word(1.5) + 1))
    exact.check_mixed("value", [3.0, 5.0], [0.5, 0.5], 4.0)
finally:
    exact.RANGE_SHARE = slack

# The exact check of the attention: every small case passes; a value moved by one word,
# a value too few or too many, the heads in another order are refused.
for name, heads, kv_heads, head, queries, keys, values in SMALL_ATTEND:
    shape = mirror.plan(heads, kv_heads, head)
    q, k, v = values_of(queries), values_of(keys), values_of(values)
    right = mirror.attend(shape, q, k, v)
    exact.check_attend(shape, q, k, v, right)
    for at in range(len(right)):
        for by in (1, -1):
            if (word(right[at]) & 0x7FFFFFFF) + by <= 0x7F7FFFFF and word(right[at]) + by >= 0:
                assert refuses(exact.check_attend, shape, q, k, v, moved(right, at, by)), (name, at, by)
    assert refuses(exact.check_attend, shape, q, k, v, right[:-1]), name
    assert refuses(exact.check_attend, shape, q, k, v, right + right[-1:]), name
    rotated = right[head:] + right[:head]
    if words(rotated) != words(right):
        assert refuses(exact.check_attend, shape, q, k, v, rotated), name
# An infinite or NaN result, and a negative zero that did not come back positive.
name, heads, kv_heads, head, queries, keys, values = case(cases.ATTEND, "two_kv_heads")
right = mirror.attend(four, queries, keys, values)
for wrong in (math.inf, -math.inf, math.nan):
    assert refuses(exact.check_attend, four, queries, keys, values, right[:7] + [wrong])
assert refuses(exact.check_attend, one, [1.0, 1.0], [1.0, 1.0], [-0.0, 0.0], [-0.0, 0.0])
# The values of the other head of keys in place of the right ones.
other = mirror.attend(four, queries, keys, values[2:] + values[:2])
assert words(other) != words(right) and refuses(exact.check_attend, four, queries, keys, values, other)
# With the shape of the pinned model: the first, a middle and the last value, moved.
name, heads, kv_heads, head, queries, keys, values = case(cases.ATTEND, "model_small_scores_5_tokens")
shape, q, k, v = mirror.plan(heads, kv_heads, head), values_of(queries), values_of(keys), values_of(values)
right = mirror.attend(shape, q, k, v)
for at in (0, 1023, 2047):
    assert refuses(exact.check_attend, shape, q, k, v, moved(right, at, 1)), at


def stopped(lines):
    """Whether the oracle stops instead of writing these lines."""
    try:
        lines({})
    except SystemExit as stop:
        return "oracle: " in str(stop)
    return False


def with_fault(module, name, fault, lines):
    """A second writing with one fault must not reach the fixture."""
    right = getattr(module, name)
    try:
        setattr(module, name, fault)
        return stopped(lines)
    finally:
        setattr(module, name, right)


right_dot, right_shares_of = mirror.dot, mirror.shares_of


def narrow_dot(first, second):
    total = 0.0
    for x, y in zip(first, second):
        total = f32.add(total, f32.mul(x, y))
    return total


def reversed_dot(first, second):
    return right_dot(first[::-1], second[::-1])


def pairwise_dot(first, second):
    sums = [f32.mul(x, y) for x, y in zip(first, second)] or [0.0]
    while len(sums) > 1:
        sums = [sum(sums[at:at + 2]) for at in range(0, len(sums), 2)]
    return f32.to_f32(sums[0])


def root_of_the_inverse(heads, kv_heads, head):
    return mirror.Heads(heads, kv_heads, head, mirror.sqrt_f32(f32.div(1.0, f32.to_f32(float(head)))))


def softmax_rounded_once(scores):
    """The softmax with the exact inverse of the 64-bit sum rounded once to 32 bits."""
    powers = [operator_mirror.exp_f32(f32.sub(score, max(scores))) for score in scores]
    total = 0.0
    for power in powers:
        total += power
    return [f32.mul(power, nearest_f32(1 / Fraction(total))) for power in powers]


def other_scale(scale):
    return lambda shape, head, queries, keys: right_shares_of(shape._replace(scale=scale(shape)), head, queries, keys)


FAULTS = (
    # A sum kept in 32 bits; additions from the last one on; additions two by two.
    ("dot", narrow_dot), ("dot", reversed_dot), ("dot", pairwise_dot),
    # Heads shared in turn and not in order; every head on the first head of keys.
    ("group_of", lambda shape, head: head % shape.kv_heads), ("group_of", lambda shape, head: 0),
    # No scale; the scale twice; the shares of the first head for every head.
    ("shares_of", other_scale(lambda shape: 1.0)),
    ("shares_of", other_scale(lambda shape: f32.mul(shape.scale, shape.scale))),
    ("shares_of", lambda shape, head, queries, keys: right_shares_of(shape, 0, queries, keys)),
    # Scores that are not turned into shares; equal shares whatever the scores.
    ("softmax", lambda scores: scores),
    ("softmax", lambda scores: [f32.to_f32(1 / len(scores))] * len(scores)),
    # The inverse of the sum rounded once: another word for one case of the shares.
    ("softmax", softmax_rounded_once),
)
# Faults in the second writing, on the small cases: the oracle stops on each of them,
# for the shares of one head and for the whole operator.
all_shares, all_attend = cases.SHARES, cases.ATTEND
try:
    cases.SHARES, cases.ATTEND = SMALL_SHARES, SMALL_ATTEND
    assert not stopped(oracle.shares_lines) and not stopped(oracle.attend_lines)
    for name, fault in FAULTS:
        for lines in (oracle.shares_lines, oracle.attend_lines):
            # No case of the whole operator has the rare sum that two roundings change.
            written = fault is softmax_rounded_once and lines is oracle.attend_lines
            assert with_fault(mirror, name, fault, lines) is not written, (name, FAULTS.index((name, fault)), lines.__name__)
    # A scale that is not the inverse of the root; then the root of the inverse, which
    # is the same word for every recorded head but 6, 7 and 17,236,289.
    assert not stopped(oracle.scale_lines)
    assert with_fault(mirror, "sqrt_f32", lambda x: x, oracle.scale_lines)
    assert with_fault(mirror, "div", lambda a, b: f32.mul(a, b), oracle.scale_lines)
    assert with_fault(mirror, "plan", root_of_the_inverse, oracle.scale_lines)
    assert [head for head in cases.HEADS if word(root_of_the_inverse(1, 1, head).scale)
            != word(mirror.plan(1, 1, head).scale)] == [6, 7, 17236289]
finally:
    cases.SHARES, cases.ATTEND = all_shares, all_attend


def both_wrong(module, name, fault, lines):
    """The same fault in the second writing and in what the exact check computes again."""
    right = getattr(module, name)
    try:
        setattr(module, name, fault)
        return with_fault(exact, name, fault, lines)
    finally:
        setattr(module, name, right)


def equal_shares(scores):
    return [f32.to_f32(1 / len(scores))] * len(scores)


def exp_two_words_up(x):
    """Two words over, for a result strictly between 0 and 1: the shares stay within the
    stated distance of a softmax, and only the check of the exponential can refuse."""
    right = right_exp(x)
    return f32.from_bits(word(right) + 2) if 0.0 < right < 1.0 else right


# A fault that the exact check would compute again in the same way is stopped by what
# is stated of the first slice: equal shares whatever the scores are not within the
# distance of a softmax, and an exponential two words off is not one of the two floats
# around the exact one. Without the check of the exponential, that one is written.
right_exp = operator_mirror.exp_f32
try:
    cases.SHARES, cases.ATTEND = SMALL_SHARES, SMALL_ATTEND
    for lines in (oracle.shares_lines, oracle.attend_lines):
        right_again = exact.shares_again
        try:
            exact.shares_again = equal_shares
            assert with_fault(mirror, "softmax", equal_shares, lines), lines.__name__
        finally:
            exact.shares_again = right_again
        assert both_wrong(operator_mirror, "exp_f32", exp_two_words_up, lines), lines.__name__
        exp_check = exact.check_exp
        try:
            exact.check_exp = lambda x, y: None
            assert not both_wrong(operator_mirror, "exp_f32", exp_two_words_up, lines), lines.__name__
        finally:
            exact.check_exp = exp_check
finally:
    cases.SHARES, cases.ATTEND = all_shares, all_attend


def exp_of_zero_one_word_under(x):
    return f32.from_bits(0x3F7FFFFF) if x == 0.0 else right_exp(x)


# The exact check does not require by itself that the largest score gives e^0 = 1: the
# check of the exponential does. An e^0 one word under 1, in both writings, is stopped
# by that check, by name.
try:
    cases.SHARES = SMALL_SHARES
    operator_mirror.exp_f32 = exact.exp_f32 = exp_of_zero_one_word_under
    try:
        oracle.shares_lines({})
        raise AssertionError("an e^0 that is not 1 was written")
    except SystemExit as stop:
        assert "exp(0) must equal 1" in str(stop), stop
finally:
    operator_mirror.exp_f32 = exact.exp_f32 = right_exp
    cases.SHARES = all_shares

# The chain of a block, on a small one: 2 heads on 1 of 4 values, 3 tokens that end at
# position 9, with and without extended positions. A fault in any of its steps is
# stopped by the check of that step: a normalization without its gain, the plan of
# another base, the table of the next position, a rotation one word off, an attention
# whose scores have no scale.
SMALL_CHAIN = tuple(
    (name, 2, 1, (4, f32.to_f32(10000.0), scaling), 7, EPSILON, [1.0, 0.5, 2.0, 1.5], [0.5, 1.5, 1.0, 2.0],
     Drawn(8, 0x1B873593, -4.0, 4.0), Drawn(12, 0xCC9E2D51, -4.0, 4.0), Drawn(12, 0xE6546B64, -4.0, 4.0))
    for name, scaling in (("plain", None), ("extended", Yarn(4.0, 8)))
)
right_rms, right_plan, right_table = operator_mirror.rms_norm, position_mirror.plan, position_mirror.table
right_rotate = position_mirror.rotate
CHAIN_FAULTS = (
    (operator_mirror, "rms_norm", lambda rows, gain, epsilon: right_rms(rows, [1.0] * len(gain), epsilon)),
    (position_mirror, "plan", lambda head, base, scaling: right_plan(head, f32.to_f32(1000.0), scaling)),
    (position_mirror, "table", lambda plan, position: right_table(plan, position + 1)),
    (position_mirror, "rotate", lambda rows, entries: moved(right_rotate(rows, entries), 3, 1)),
    (mirror, "shares_of", other_scale(lambda shape: 1.0)),
)
all_chains = cases.CHAIN
try:
    cases.CHAIN = SMALL_CHAIN
    assert not stopped(oracle.chain_lines) and len(oracle.chain_lines({})) == 2
    for module, name, fault in CHAIN_FAULTS:
        assert with_fault(module, name, fault, oracle.chain_lines), name
    for each in SMALL_CHAIN:
        cases.CHAIN = (each,)
        for module, name, fault in CHAIN_FAULTS[2:]:
            assert with_fault(module, name, fault, oracle.chain_lines), (each[0], name)
finally:
    cases.CHAIN = all_chains

# The fixture is the one that the oracle computes, with the distances that the page quotes.
lines, measured = oracle.build()
assert "\n".join(lines) + "\n" == RECORDED
assert oracle.summary(lines, measured) == SUMMARY, oracle.summary(lines, measured)
recorded = RECORDED.splitlines()
assert recorded[:3] == oracle.HEADER and all(not line.startswith("#") for line in recorded[3:])
kinds = [line.split("\t")[0] for line in recorded[3:]]
assert {kind: kinds.count(kind) for kind in dict.fromkeys(kinds)} == {
    "scale": 13, "shares": 21, "attend": 18, "chain": 2}
# One altered word is found, and a missing or added line too.
altered = list(lines)
at = next(index for index, line in enumerate(lines) if "\tsame_keys_3_tokens\t" in line)
altered[at] = altered[at].replace("3eaaaaab,3eaaaaab,3eaaaaab", "3eaaaaab,3eaaaaab,3eaaaaac")
assert at == 17 and altered[at] != lines[at] and "line 18 differs" in oracle.difference(lines, altered)
assert len(lines) == 57 and "56 lines, computed 57" in oracle.difference(lines, lines[:-1])
assert "58 lines, computed 57" in oracle.difference(lines, lines + lines[-1:])
assert oracle.difference(lines, lines) is None


def run(*arguments):
    return subprocess.run([sys.executable, str(SCRIPTS / "attention_oracle.py"), *map(str, arguments)],
                          capture_output=True, text=True)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    # Without --write or --check nothing is computed: the command line is refused at once.
    neither = run()
    assert neither.returncode == 2 and "one of the arguments --write --check is required" in neither.stderr, neither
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
    assert RECORDED.count("405d8ed3,409d5b18,41c7376f,420bae57") == 1
    copy.write_text(RECORDED.replace("405d8ed3,409d5b18,41c7376f,420bae57", "405d8ed3,409d5b18,41c7376f,420bae56"),
                    encoding="utf-8")
    changed = run("--check", copy)
    at = next(number for number, line in enumerate(recorded, start=1) if "\teach_head_its_own\t" in line)
    assert changed.returncode != 0 and f"line {at} differs" in changed.stderr, changed
    assert "matches" not in changed.stdout

print("Attention oracle: its arithmetic, its exact checks and its comparison refuse what is wrong.")
