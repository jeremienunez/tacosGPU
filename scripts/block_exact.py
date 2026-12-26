"""The steps of a block, each held against exact arithmetic.

The product of a table is computed again on whole numbers, in block_whole.py: each value
must be that word. Every other step goes through the exact check of the slice that it
comes from. The order of the steps is written here a second time, from docs/BLOCK.md: a
result of the mirror is checked from the results that the page says it is made of.
"""
from fractions import Fraction

import attention_exact
import operator_exact
import position_exact_rotary as rotary_exact
import position_mirror
from block_whole import sum_of_products, whole
from operator_float32 import bits
from operator_fractions import is_finite


def require(condition, message):
    if not condition:
        raise SystemExit(f"block oracle: {message}")


def note(measured, name, distance):
    """Keep the largest distance seen under a name; a check that states none gives None."""
    if distance is not None:
        measured[name] = max(measured.get(name, 0), distance)


def check_product(name, table, row, result):
    """Each value is the word that the sum of products of its row gives on whole numbers.
    Returns the largest share used of the stated distance to the exact sum."""
    (rows, cols), weights = table
    require(len(row) == cols and len(result) == rows,
            f"{name}: {len(result)} results and a row of {len(row)} for a table of {rows} by {cols}")
    require(all(is_finite(x) for x in row), f"{name}: a value of the row is infinite or not a number")
    given, worst = [whole(x) for x in row], Fraction(0)
    for index in range(rows):
        found = sum_of_products([whole(w) for w in weights[index * cols:(index + 1) * cols]], given)
        require(found is not None, f"{name}: row {index} leaves the 32-bit range")
        word, used = found
        require(bits(result[index]) == bits(word), f"{name}: row {index} is {result[index]!r}, not {word!r}")
        require(used <= 1, f"{name}: row {index} uses {float(used)} of its allowance")
        worst = max(worst, used)
    return worst


def check_step(weights, figures, power, slower, position, state, keys, values, found):
    """Every result of one step of the mirror, from the results that it is made of.
    `keys` and `values` are the rows of the tokens seen before; `power` and `slower` are
    what the exact check of the plan of the positions gives. Returns the largest
    distances."""
    measured, epsilon, rotary = {}, figures.epsilon, figures.rotary

    def norm(values_in, gains, result):
        note(measured, "rms_norm", operator_exact.check_rms_norm(values_in, weights[gains], epsilon, result))

    def times(name, tensor, row, result):
        note(measured, "product", check_product(name, weights[tensor], row, result))

    norm(state, "attn_norm", found.normalized)
    times("queries", "attn_q", found.normalized, found.queries)
    times("key", "attn_k", found.normalized, found.key)
    times("value", "attn_v", found.normalized, found.value)
    angles = position_mirror.angles(rotary, position)
    rotary_exact.check_table(rotary, position, angles, found.table, power, slower)
    norm(found.queries, "attn_q_norm", found.queries_normalized)
    note(measured, "rotate", rotary_exact.check_rotate(found.queries_normalized, found.table, found.queries_turned))
    norm(found.key, "attn_k_norm", found.key_normalized)
    note(measured, "rotate", rotary_exact.check_rotate(found.key_normalized, found.table, found.key_turned))
    score, soft, mix = attention_exact.check_attend(
        figures.heads, found.queries_turned, keys + found.key_turned, values + found.value, found.mixed)
    for name, distance in (("score", score), ("softmax", soft), ("mix", mix)):
        note(measured, name, distance)
    times("attention", "attn_output", found.mixed, found.attention)
    note(measured, "add", operator_exact.check_add(state, found.attention, found.middle))
    norm(found.middle, "ffn_norm", found.feed_normalized)
    times("gate", "ffn_gate", found.feed_normalized, found.gate)
    times("up", "ffn_up", found.feed_normalized, found.up)
    note(measured, "swiglu", operator_exact.check_swiglu(found.gate, found.up, found.activated))
    times("feed-forward", "ffn_down", found.activated, found.feed_forward)
    note(measured, "add", operator_exact.check_add(found.middle, found.feed_forward, found.state))
    return measured


def check_scores(tokens, gains, epsilon, state, normalized, result):
    """The output scores: the normalization of the last state, then its product by the
    table of tokens. Returns the largest distances."""
    measured = {}
    note(measured, "rms_norm", operator_exact.check_rms_norm(state, gains, epsilon, normalized))
    note(measured, "product", check_product("scores", tokens, normalized, result))
    return measured
