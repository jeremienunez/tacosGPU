"""One token through one block, and the output scores, written a second time.

Each function follows docs/BLOCK.md operation for operation, in Python. The product of a
table by a row is the one new operation: its sum of products is the one of
attention_mirror.py. Every other step is a mirror of an earlier slice. Nothing here
imports the Rust code: the record that the Rust tests read is written from here.

A table is its rows and columns, then its weights row after row, as the script of the
weights decodes them. Gains are a list of values.
"""
from collections import namedtuple

import attention_mirror
import position_mirror
from operator_mirror import Refused, add_rows, require_finite, rms_norm, swiglu

# What a block computes with, beside its weights: the width of the model, the width of
# its feed-forward layer, the epsilon of every normalization, and the two plans.
Figures = namedtuple("Figures", "width feed_forward epsilon heads rotary")
# Everything that one token gives in one block, in the order that it is computed.
Step = namedtuple("Step", "normalized queries key value table queries_normalized queries_turned "
                  "key_normalized key_turned mixed attention middle feed_normalized gate up "
                  "activated feed_forward state")


def product(table, row):
    """A table by a row. For each row of the table: 32-bit products, added in order in a
    64-bit sum that is rounded once to 32 bits."""
    (rows, cols), weights = table
    if len(row) != cols:
        raise Refused("InvalidLength")
    require_finite(row, "NonFiniteInput")
    result = [attention_mirror.dot(weights[start:start + cols], row)
              for start in range(0, rows * cols, cols)]
    require_finite(result, "NonFiniteOutput")
    return result


def step(weights, figures, position, state, keys, values, attend=None):
    """One token through one block. `weights` gives each tensor of the block under the
    short name of its file; `keys` and `values` are the rows of the tokens seen before.
    The key and the value of the token come back in the step: they join those rows.
    `attend` replaces these rows: it takes the queries, the key and the value of the token, and
    gives the mixed values, for a cache that keeps its rows in another way."""
    if len(state) != figures.width:
        raise Refused("InvalidLength")
    epsilon = figures.epsilon
    normalized = rms_norm(state, weights["attn_norm"], epsilon)
    queries = product(weights["attn_q"], normalized)
    key = product(weights["attn_k"], normalized)
    value = product(weights["attn_v"], normalized)
    table = position_mirror.table(figures.rotary, position)
    queries_normalized = rms_norm(queries, weights["attn_q_norm"], epsilon)
    queries_turned = position_mirror.rotate(queries_normalized, table)
    key_normalized = rms_norm(key, weights["attn_k_norm"], epsilon)
    key_turned = position_mirror.rotate(key_normalized, table)
    if attend is None:
        mixed = attention_mirror.attend(figures.heads, queries_turned, keys + key_turned,
                                        values + value)
    else:
        mixed = attend(queries_turned, key_turned, value)
    attention = product(weights["attn_output"], mixed)
    middle = add_rows(state, attention)
    feed_normalized = rms_norm(middle, weights["ffn_norm"], epsilon)
    gate = product(weights["ffn_gate"], feed_normalized)
    up = product(weights["ffn_up"], feed_normalized)
    activated = swiglu(gate, up)
    feed_forward = product(weights["ffn_down"], activated)
    return Step(normalized, queries, key, value, table, queries_normalized, queries_turned,
                key_normalized, key_turned, mixed, attention, middle, feed_normalized, gate, up,
                activated, feed_forward, add_rows(middle, feed_forward))


def scores(tokens, gains, epsilon, state):
    """The output scores of one token: its last state, normalized with the output gains,
    then the product by the table of tokens. Returns the normalized state too."""
    if len(state) != len(gains):
        raise Refused("InvalidLength")
    normalized = rms_norm(state, gains, epsilon)
    return normalized, product(tokens, normalized)


def working_len(figures, visible):
    """How many values the working row of a block holds: three rows of the width, two of
    queries, two heads, two rows of the feed-forward, and one value per visible token."""
    heads = figures.heads
    return (3 * figures.width + 2 * heads.heads * heads.head + 2 * heads.head
            + 2 * figures.feed_forward + visible)
