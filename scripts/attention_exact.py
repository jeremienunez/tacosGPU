"""How far the attention is from exact arithmetic, and the words that it must give.

The scale, the scores, the shares and the mixed values are computed again on fractions,
each operation rounded on whole numbers to 32 or to 64 bits: the words of the mirror
must be those words. The exponentials that the shares are built from are those of
operator_mirror.py, and each one goes through its check of operator_exact.py. The
checks then measure what docs/ATTENTION.md states about the exact values.
"""
import math
from fractions import Fraction

from operator_exact import check_exp, check_softmax, check_sqrt
from operator_float32 import bits
from operator_fractions import exact_sqrt, is_finite, steps
from operator_mirror import exp_f32
from position_exact_rotary import product, total
from position_fractions import nearest_f32

# Stated: a sum of products is within this share of the sum of their sizes, plus one
# smallest 32-bit step per term and one more, of the exact sum. 3 * 2^-24 covers the
# rounding of each product, the additions in 64 bits and the rounding of the sum to 32
# bits, for up to 2^24 terms.
SUM_SHARE, SMALLEST_STEP = Fraction(3, 1 << 24), Fraction(1, 1 << 149)
# Stated: the scale is within this many steps of 1 / sqrt(head), for a head of up to
# 2^24 values. The root is rounded, then its inverse.
SCALE_STEPS = Fraction(3, 2)
LARGEST_EXACT_HEAD = 1 << 24
# Stated: a mixed value is between the smallest and the largest value it mixes, within
# this share of the largest of them in size and the smallest steps of the sum.
RANGE_SHARE = Fraction(1, 1 << 21)


def require(condition, message):
    if not condition:
        raise SystemExit(f"attention oracle: {message}")


def same_word(name, value, expected):
    require(bits(value) == bits(expected), f"{name}: {value!r} is not {expected!r}")


def nearest_wide(exact):
    """The 64-bit float nearest to a fraction, ties to the even one, on whole numbers."""
    if exact == 0:
        return 0.0
    magnitude = abs(exact)
    exponent = magnitude.numerator.bit_length() - magnitude.denominator.bit_length()
    if Fraction(2) ** exponent > magnitude:
        exponent -= 1
    step = Fraction(2) ** (max(exponent, -1022) - 52)
    count = magnitude / step
    whole = count.numerator // count.denominator
    rest = count - whole
    if rest > Fraction(1, 2) or (rest == Fraction(1, 2) and whole % 2):
        whole += 1
    return math.copysign(float(whole * step), exact)


def wide_sum(terms):
    """The terms added in order in 64 bits. The sum starts as a positive zero; a sum
    that comes back to zero is a positive zero too."""
    result = 0.0
    for term in terms:
        result = nearest_wide(Fraction(result) + Fraction(term))
    return result


def allowance_used(name, value, first, second):
    """The share that a sum of products uses of its stated distance to the exact sum."""
    exact = [Fraction(x) * Fraction(y) for x, y in zip(first, second)]
    allowed = SUM_SHARE * sum(map(abs, exact)) + (len(exact) + 1) * SMALLEST_STEP
    used = abs(Fraction(value) - sum(exact)) / allowed
    require(used <= 1, f"{name}: {value!r} uses {float(used)} of its allowance")
    return used


def dot_again(name, first, second):
    """The word that 32-bit products, a 64-bit sum and one rounding to 32 bits give, and
    the share it uses of the stated distance to the exact sum of products."""
    products = [product(x, y) for x, y in zip(first, second)]
    require(all(is_finite(value) for value in products), f"{name}: a product leaves the 32-bit range")
    word = nearest_f32(Fraction(wide_sum(products)))
    require(is_finite(word), f"{name}: the sum leaves the 32-bit range")
    return word, allowance_used(name, word, first, second)


def check_scale(shape):
    """The scale is the word that a correctly rounded root, then its inverse, give.
    Returns its distance to 1 / sqrt(head), in steps, where one is stated."""
    size = nearest_f32(Fraction(shape.head))
    root = nearest_f32(exact_sqrt(Fraction(size)))
    # Whole numbers only: the root lies between the squares of the midpoints around it.
    check_sqrt(size, root)
    same_word("scale", shape.scale, nearest_f32(1 / Fraction(root)))
    # Past 2^24 values the size of a head is not a 32-bit float: no distance is stated.
    if shape.head > LARGEST_EXACT_HEAD:
        return None
    distance = steps(shape.scale, 1 / exact_sqrt(Fraction(shape.head)))
    require(distance <= SCALE_STEPS, f"scale {shape.scale!r} is {float(distance)} steps away")
    return distance


def group_of(shape, head):
    """The head of keys and values of a head of queries: heads are shared in order."""
    return head * shape.kv_heads // shape.heads


def scores_again(shape, head, queries, keys):
    """The scaled scores of one head, and the largest share used by a score."""
    first, width = group_of(shape, head) * shape.head, shape.kv_heads * shape.head
    query = queries[head * shape.head:(head + 1) * shape.head]
    scores, used = [], Fraction(0)
    for start in range(first, len(keys), width):
        score, share = dot_again("score", keys[start:start + shape.head], query)
        used = max(used, share)
        scores.append(product(score, shape.scale))
    return scores, used


def shares_again(scores):
    """The shares that the definition fixes: e^(score - max), over their 64-bit sum."""
    highest = max(scores, key=Fraction)
    powers = []
    for score in scores:
        difference = total(score, -highest)
        power = exp_f32(difference)
        # The exponential is a fixed word too: one of the two floats around e^x.
        check_exp(difference, power)
        powers.append(power)
    # The largest score gives e^0, which its check requires to be 1: the sum is not zero.
    # Its inverse is rounded twice, to 64 bits and then to 32 bits.
    whole = Fraction(wide_sum(powers))
    scale = nearest_f32(Fraction(nearest_wide(1 / whole)))
    return [product(power, scale) for power in powers]


def check_shares(shape, head, queries, keys, result):
    """Every share is the word that the same operations give on fractions. Returns the
    largest shares used of the allowance of a score and of the allowance of the softmax."""
    scores, used = scores_again(shape, head, queries, keys)
    for token, (share, word) in enumerate(zip(result, shares_again(scores))):
        same_word(f"share of token {token} for head {head}", share, word)
    # The check of the first slice also refuses shares that are not one per token.
    return used, check_softmax(scores, result)


def check_range(name, mixed, y):
    """A mixed value lies among the values that it mixes, give or take the stated slack."""
    sizes = [Fraction(value) for value in mixed]
    slack = RANGE_SHARE * max(map(abs, sizes)) + (len(sizes) + 1) * SMALLEST_STEP
    require(min(sizes) - slack <= Fraction(y), f"{name}: {y!r} is under the values that it mixes")
    require(Fraction(y) <= max(sizes) + slack, f"{name}: {y!r} is over the values that it mixes")


def check_mixed(name, mixed, taken, y):
    """One value of the output: its word, then where it lies among the values it mixes."""
    word, used = dot_again(name, mixed, taken)
    same_word(name, y, word)
    check_range(name, mixed, y)
    return used


def check_attend(shape, queries, keys, values, result):
    """Every word of the output is the one that the same operations give on fractions,
    with the head of values that each head of queries shares. Returns the largest shares
    used of the allowances of a score, of the softmax and of a mixed value."""
    width = shape.kv_heads * shape.head
    require(len(result) == shape.heads * shape.head,
            f"attend: {len(result)} results for {shape.heads} heads of {shape.head}")
    rows = [values[start:start + width] for start in range(0, len(values), width)]
    score, soft, mix = Fraction(0), None, Fraction(0)
    for head in range(shape.heads):
        scores, used = scores_again(shape, head, queries, keys)
        taken = shares_again(scores)
        share = check_softmax(scores, taken)
        score = max(score, used)
        soft = max((value for value in (soft, share) if value is not None), default=None)
        first = group_of(shape, head) * shape.head
        for index in range(shape.head):
            mixed = [row[first + index] for row in rows]
            name = f"value {index} of head {head}"
            mix = max(mix, check_mixed(name, mixed, taken, result[head * shape.head + index]))
    return score, soft, mix
