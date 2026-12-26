"""Rows that tell the sum of products of a table from other ways to add.

A drawn row gives nearly the same result however its products are added: an order or a
rounding that is not the one of docs/BLOCK.md could pass. Each row made here gives
another word with one of the other ways, which are written out below. The script
refuses to record a row that does not.
"""
import math

from attention_mirror import dot
from operator_float32 import add, mul, to_f32

BLOCK_WEIGHTS = 128
# Far enough apart for a 64-bit sum to lose the small one, and for a 32-bit sum only.
FAR, NEAR = 2.0 ** 60, 2.0 ** 30
# One 32-bit step over 1: its product by a scale needs more than 24 digits.
STEP_OVER_ONE = 1.0 + 2.0 ** -23


def narrow_sum(weights, row):
    """The products added in a 32-bit sum."""
    total = 0.0
    for w, x in zip(weights, row):
        total = add(total, mul(w, x))
    return total


def wide_products(weights, row):
    """The products kept in 64 bits before they are added."""
    total = 0.0
    for w, x in zip(weights, row):
        total += w * x
    return to_f32(total)


def factored(weights, row):
    """For each block of 128 weights, the values added with their signs, then one
    product by the size of the weights of the block."""
    total = 0.0
    for start in range(0, len(weights), BLOCK_WEIGHTS):
        signed = 0.0
        for w, x in zip(weights[start:start + BLOCK_WEIGHTS], row[start:start + BLOCK_WEIGHTS]):
            signed += x * math.copysign(1.0, w)
        total += abs(weights[start]) * signed
    return to_f32(total)


def reverse(weights, row):
    """The products added from the last to the first."""
    return dot(weights[::-1], row[::-1])


def pairs(weights, row):
    """The products added two by two, then the sums two by two, down to one."""
    terms = [mul(w, x) for w, x in zip(weights, row)]
    while len(terms) > 1:
        terms = [terms[index] + terms[index + 1] for index in range(0, len(terms) - 1, 2)] + (
            terms[-1:] if len(terms) % 2 else [])
    return to_f32(terms[0])


def by_groups(weights, row):
    """The products of each block of 128 weights added apart, then the blocks."""
    total = 0.0
    for start in range(0, len(weights), BLOCK_WEIGHTS):
        part = 0.0
        for w, x in zip(weights[start:start + BLOCK_WEIGHTS], row[start:start + BLOCK_WEIGHTS]):
            part += mul(w, x)
        total += part
    return to_f32(total)


def lanes(count):
    """The products added in `count` sums kept apart, a column after the other, then the
    sums added: what a kernel that works on several values at once does."""
    def way(weights, row):
        sums = [0.0] * count
        for column, (w, x) in enumerate(zip(weights, row)):
            sums[column % count] += mul(w, x)
        total = 0.0
        for part in sums:
            total += part
        return to_f32(total)
    way.__name__ = f"lanes_{count}"
    return way


LANES = tuple(lanes(count) for count in (2, 4, 8, 16))


def placed(weights, values):
    """A row of zeros but for the given columns, each value with the sign of its weight."""
    row = [0.0] * len(weights)
    for column, value in values.items():
        row[column] = math.copysign(1.0, weights[column]) * value
    return row


def made_for(weights):
    """The five rows made for one row of a table, each with its name and the other ways
    that it must tell from the definition. Each value is given the sign of its weight,
    so that the products have the signs written here."""
    sign = [math.copysign(1.0, w) for w in weights[:4]]
    rest = [0.0] * (len(weights) - 4)
    second = BLOCK_WEIGHTS
    return [
        # Large, small, minus large, small: in order the first small one is lost and the
        # second one stays; the other orders lose both.
        ("order", [sign[0] * FAR, sign[1], -sign[2] * FAR, sign[3]] + rest, (reverse, pairs)),
        # Large, small, minus large: 64 bits keep the small one, 32 bits lose it.
        ("sum", [sign[0] * NEAR, sign[1], -sign[2] * NEAR, 0.0] + rest, (narrow_sum,)),
        # A product that 32 bits round, less the size of a weight: what is left is the
        # rounded part or the exact one.
        ("rounding", [sign[0] * STEP_OVER_ONE, -sign[1], 0.0, 0.0] + rest, (wide_products, factored)),
        # Large, small, then sixteen columns further minus large, small: in order one
        # small product is lost; sums kept apart keep both.
        ("lanes", placed(weights, {0: FAR, 1: 1.0, 16: -FAR, 17: 1.0}), LANES),
        # Small in the first block of weights; large, minus large, small in the second:
        # in order the first small one is lost; a sum for each block keeps it.
        ("groups", placed(weights, {0: 1.0, second: FAR, second + 1: -FAR, second + 2: 1.0}), (by_groups,)),
    ]


def written_rows(table, require):
    """The five rows, made for the first row of the table that tells every other way
    apart. Returns each name with its row."""
    (rows, cols), weights = table
    for start in range(0, rows * cols, cols):
        chosen = weights[start:start + cols]
        made = made_for(chosen)
        if all(way(chosen, row) != dot(chosen, row) for _, row, ways in made for way in ways):
            return [(name, row) for name, row, _ in made]
    require(False, "no row of the table tells the sum of products from the other ways to add")
