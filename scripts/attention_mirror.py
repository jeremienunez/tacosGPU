"""Grouped-query attention, written a second time.

Each function follows docs/ATTENTION.md operation for operation, in Python, with the
32-bit arithmetic of operator_float32.py and the square root and the softmax of
operator_mirror.py. It shares no code with the Rust crate: the fixture that the Rust
tests read is written from here.

Queries are one row of `heads` heads. Keys and values are one row per visible token,
each of `kv_heads` heads. A head is `head` values.
"""
from collections import namedtuple
from fractions import Fraction

from operator_float32 import div, mul, to_f32
from operator_mirror import Refused, is_finite, require_finite, softmax, sqrt_f32

# What a model fixes: its heads of queries, the heads of keys and values that they
# share, the values of one head, and the scale of the scores, 1 / sqrt(head).
Heads = namedtuple("Heads", "heads kv_heads head scale")


def plan(heads, kv_heads, head):
    """Refuses a count of zero and heads of queries that the others do not divide."""
    if heads == 0 or kv_heads == 0 or head == 0 or heads % kv_heads:
        raise Refused("InvalidShape")
    # The size is rounded to 32 bits once, as `head as f32` does: through a 64-bit float
    # it would be rounded twice, and a size past 2^53 can then fall on another float.
    step = 1 << max(0, head.bit_length() - 24)
    size = float(round(Fraction(head, step)) * step)
    return Heads(heads, kv_heads, head, div(1.0, sqrt_f32(size)))


def dot(first, second):
    """32-bit products, added in order in a 64-bit sum that is rounded once to 32 bits."""
    total = 0.0
    for x, y in zip(first, second):
        total += mul(x, y)
    return to_f32(total)


def group_of(shape, head):
    """The head of keys and values that a head of queries reads."""
    return head // (shape.heads // shape.kv_heads)


def tokens_of(shape, rows):
    """The rows of one head of keys or values, token by token."""
    width = shape.kv_heads * shape.head
    return [rows[start:start + width] for start in range(0, len(rows), width)]


def require_rows(shape, queries, keys):
    if len(queries) != shape.heads * shape.head:
        raise Refused("InvalidLength")
    if not keys or len(keys) % (shape.kv_heads * shape.head):
        raise Refused("InvalidLength")


def shares_of(shape, head, queries, keys):
    """How much of each visible token one head takes: the scaled scores, then softmax."""
    group = group_of(shape, head)
    query = queries[head * shape.head:(head + 1) * shape.head]
    scores = []
    for row in tokens_of(shape, keys):
        score = dot(row[group * shape.head:(group + 1) * shape.head], query)
        if not is_finite(score):
            raise Refused("NonFiniteOutput")
        scores.append(mul(score, shape.scale))
    return softmax(scores)


def shares(shape, head, queries, keys):
    """The shares of one head, with the refusals of the operator."""
    if head >= shape.heads:
        raise Refused("RowOutOfRange")
    require_rows(shape, queries, keys)
    require_finite(queries, "NonFiniteInput")
    require_finite(keys, "NonFiniteInput")
    return shares_of(shape, head, queries, keys)


def attend(shape, queries, keys, values):
    """For each head of queries, the values of its head of values, mixed by its shares."""
    require_rows(shape, queries, keys)
    if len(values) != len(keys):
        raise Refused("InvalidLength")
    require_finite(queries, "NonFiniteInput")
    require_finite(keys, "NonFiniteInput")
    require_finite(values, "NonFiniteInput")
    rows = tokens_of(shape, values)
    output = []
    for head in range(shape.heads):
        taken = shares_of(shape, head, queries, keys)
        first = group_of(shape, head) * shape.head
        for index in range(first, first + shape.head):
            mixed = dot([row[index] for row in rows], taken)
            if not is_finite(mixed):
                raise Refused("NonFiniteOutput")
            output.append(mixed)
    return output
