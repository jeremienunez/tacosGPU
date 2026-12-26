"""model_block.py reproduces the record of the block and refuses what contradicts it.

No model file: the script builds the file of the small model in memory. The cases give
each exact check a wrong value, late in a result, to see it refuse: the product of a
table on whole numbers, held first against the check on fractions of the attention, then
each of the eighteen results of one step of a block, and the scores. Other cases give a
step the weights, the rows or the position of another, replace the sum of products by
another way to add, alter the record, and give the script the manifest of the pinned
model with little memory. One token is taken through a block with and without the rows
of the token before it: two states, each the one of the record.
"""
import os
import subprocess
import sys
from contextlib import redirect_stdout
from fractions import Fraction
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import attention_exact  # noqa: E402
import attention_mirror  # noqa: E402
import block_exact  # noqa: E402
import block_mirror  # noqa: E402
import block_orders  # noqa: E402
import block_whole  # noqa: E402
import model_block  # noqa: E402
import model_configuration  # noqa: E402
import model_weights  # noqa: E402
import position_mirror  # noqa: E402
from model_memory import read_lines  # noqa: E402
from operator_float32 import bits, fingerprint, from_bits, uniform  # noqa: E402
from operator_mirror import Refused  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures"
RECORD = FIXTURES / "block" / "small_block.tsv"
WEIGHTS_RECORD = FIXTURES / "weights" / "small_weights.tsv"
BONSAI = FIXTURES / "bonsai-1.7b" / "reference_directory.tsv"
PINNED_RECORD = FIXTURES / "bonsai-1.7b" / "configuration.tsv"
RECORDED = RECORD.read_text(encoding="utf-8")
PREFIX = "model_block.py: "
TOO_LARGE = "model_weights.py: model exceeds oracle limit of 2000000 values"
# The address space of a script run under a limit, in MiB.
PINNED_LIMIT, LONG_FILE_LIMIT = 48, 96
INFINITY = float("inf")
# What the script says of its largest distances to exact arithmetic: docs/BLOCK.md gives
# the two that are held to a stated distance, not to the word.
DISTANCES = ("Largest distances: add 0.500, mix 0.539, product 0.371, rms_norm 2.725, rotate 0.593, score 0.301, "
             "softmax 0.343, swiglu 2.152.")
problems = []


def answer(action, *arguments):
    """What a function of the script gives, or the text of its refusal."""
    try:
        return action(*arguments)
    except SystemExit as refused:
        return str(refused.code)
    except Refused as refused:
        return f"Refused: {refused}"


def must(what, found, expected):
    if found != expected:
        shown = found if isinstance(found, str) else f"no refusal: {str(found)[:80]}"
        problems.append(f"{what}: expected `{expected}`, got: {shown}")


def must_start(what, found, start):
    if not (isinstance(found, str) and found.startswith(start)):
        problems.append(f"{what}: expected a refusal that starts with `{start}`, got: {str(found)[:120]}")


def run(*arguments, limit=None, code=None):
    def limit_memory():
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (limit << 20, limit << 20))

    command = ["-c", code] if code else [str(SCRIPTS / "model_block.py")]
    return subprocess.run([sys.executable, *command, *map(str, arguments)], capture_output=True,
                          text=True, preexec_fn=limit_memory if limit else None)


def with_patch(module, name, replacement, action, *arguments):
    """What an action answers while a function of a module is replaced."""
    real = getattr(module, name)
    setattr(module, name, replacement)
    try:
        return answer(action, *arguments)
    finally:
        setattr(module, name, real)


def moved(values, place, change):
    """The values with one of them changed; -1 is the last."""
    place %= len(values)
    return values[:place] + [change(values[place])] + values[place + 1:]


def one_step(value):
    return from_bits(bits(value) + 1)


def words(count, seed):
    """Finite 32-bit floats of every size and sign: xorshift32, one word per step. A word
    whose exponent is all ones loses a bit of it."""
    state, values = seed, []
    for _ in range(count):
        state ^= (state << 13) & 0xFFFFFFFF
        state ^= state >> 17
        state ^= (state << 5) & 0xFFFFFFFF
        values.append(from_bits(state & 0xFF7FFFFF if state >> 23 & 0xFF == 0xFF else state))
    return values


def whole_number_cases():
    """The sum of products on whole numbers gives the words and the shares of the check
    on fractions of the attention, on short rows of every kind of value."""
    edges = [from_bits(word) for word in (0, 0x80000000, 1, 0x80000001, 0x007FFFFF, 0x00800000,
                                          0x7F7FFFFF, 0xFF7FFFFF, 0x3F800000, 0x3F800001, 0x33800000)]
    rows = [(words(length, 0x1000 + length + 7 * number), words(length, 0x2000 + length + 11 * number))
            for number in range(40) for length in range(1, 9)]
    rows += [(uniform(length, 0x3000 + length, -4.0, 4.0), uniform(length, 0x4000 + length, -4.0, 4.0))
             for length in (1, 2, 3, 8, 64, 200)]
    rows += [([a, b], [c, d]) for a in edges for b in edges[:4] for c in edges[6:] for d in edges[:3]]
    # Two sums made to tell. 1 + 2^-24 + 2^-53 is 1 when the 64-bit sum keeps 53 digits,
    # and one step more with 54. Two products out of the range, of opposite signs, give
    # no word: they do not cancel.
    made = [([1.0, from_bits(0x33800000), from_bits(0x25000000)], [1.0, 1.0, 1.0]),
            ([edges[6], edges[6]], [2.0, -2.0])]
    rows += made
    one, cancelled = (block_whole.sum_of_products(list(map(block_whole.whole, first)), list(map(block_whole.whole, second)))
                      for first, second in made)
    if one is None or bits(one[0]) != 0x3F800000:
        problems.append(f"1 + 2^-24 + 2^-53 on whole numbers: expected 1.0, got {one}")
    if cancelled is not None:
        problems.append(f"two products out of the range, of opposite signs, on whole numbers: expected no word, got {cancelled}")
    same = refused = 0
    for first, second in rows:
        found = block_whole.sum_of_products(list(map(block_whole.whole, first)), list(map(block_whole.whole, second)))
        wanted = answer(attention_exact.dot_again, "sum", first, second)
        if found is None or isinstance(wanted, str):
            refused += 1
            if not (found is None and isinstance(wanted, str) and "leaves the 32-bit range" in wanted):
                problems.append(f"a sum out of range: whole numbers {found}, fractions {wanted}")
        elif (bits(found[0]), found[1]) != (bits(wanted[0]), wanted[1]):
            problems.append(f"whole numbers give {found}, fractions {wanted}, for {first} by {second}")
        else:
            same += 1
        if found is not None and bits(found[0]) != bits(attention_mirror.dot(first, second)):
            problems.append(f"whole numbers give {found[0]!r}, the mirror another word, for {first} by {second}")
    # The counts that docs/BLOCK.md gives.
    assert (same, refused) == (779, 209), (same, refused)
    return same, refused


def product_cases():
    """The exact check of a product refuses a wrong word wherever it is."""
    table = ((6, 5), uniform(30, 0x51, -3.0, 3.0))
    row = uniform(5, 0x52, -2.0, 2.0)
    result = block_mirror.product(table, row)
    zeros = block_mirror.product(table, [0.0] * 5)
    assert [bits(value) for value in zeros] == [0] * 6
    large = from_bits(0x7F7FFFFF)
    start = "block oracle: p: "
    cases = [
        ("the product of the mirror", row, result, None),
        ("the last value one step away", row, moved(result, -1, one_step), start + "row 5 is "),
        ("the first value one step away", row, moved(result, 0, one_step), start + "row 0 is "),
        ("the last value with the other sign", row, moved(result, -1, lambda y: -y), start + "row 5 is "),
        ("the last value not a number", row, moved(result, -1, lambda y: y * INFINITY * 0.0), start + "row 5 is "),
        ("the last value infinite", row, moved(result, -1, lambda y: INFINITY), start + "row 5 is "),
        ("one value short", row, result[:-1], start + "5 results and a row of 5 for a table of 6 by 5"),
        ("one value more", row, result + result[-1:], start + "7 results and a row of 5 for a table of 6 by 5"),
        ("a row one value short", row[:-1], result, start + "6 results and a row of 4 for a table of 6 by 5"),
        ("a negative zero for a sum of zeros", [0.0] * 5, moved(zeros, -1, lambda y: -0.0), start + "row 5 is "),
        ("an infinite value late in the row", moved(row, -1, lambda x: INFINITY), result,
         start + "a value of the row is infinite or not a number"),
        ("a value that is no number late in the row", moved(row, -1, lambda x: INFINITY * 0.0), result,
         start + "a value of the row is infinite or not a number"),
    ]
    for what, given, found, expected in cases:
        refusal = answer(block_exact.check_product, "p", table, given, found)
        if expected is None:
            if isinstance(refusal, str):
                problems.append(f"check of a product, {what}: {refusal}")
        else:
            must_start(f"check of a product, {what}", refusal, expected)
    # A row that takes a sum out of the 32-bit range has no word to hold a result to.
    refusal = answer(block_exact.check_product, "p", table, [large] * 5, result)
    if not (isinstance(refusal, str) and refusal.startswith(start + "row ") and refusal.endswith(" leaves the 32-bit range")):
        problems.append(f"check of a product, a row that takes a sum out of range: {refusal}")
    # A word further from the exact sum than its page states is refused: seen with a
    # share of the sizes far under the stated one, which the right word itself exceeds.
    must_start("check of a product, the right words held to a share of 2^-60",
               with_patch(block_whole, "SUM_SHARE", Fraction(1, 1 << 60), block_exact.check_product, "p", table, row, result),
               start + "row 0 uses ")
    # The mirror refuses the rows that the engine refuses.
    for what, given, expected in (("a row one value short", row[:-1], "Refused: InvalidLength"),
                                  ("a late value that is no number", moved(row, -1, lambda x: INFINITY * 0.0),
                                   "Refused: NonFiniteInput"),
                                  ("a late infinite value", moved(row, -1, lambda x: -INFINITY), "Refused: NonFiniteInput"),
                                  ("a result out of range", [large] * 5, "Refused: NonFiniteOutput")):
        must(f"the product of the mirror, {what}", answer(block_mirror.product, table, given), expected)
    return len(cases) + 5


def way_cases():
    """Each other way to add, on sums short enough to be made by hand. What is written
    here is what each way must give: a way that added by groups of another size, or in
    another count of sums kept apart, would still differ from the definition on the
    written rows, and would not be the way that docs/BLOCK.md names. Nor may one way
    pass for another, or for the definition."""
    far, near, step = block_orders.FAR, block_orders.NEAR, block_orders.STEP_OVER_ONE
    ones, steps = [1.0] * 256, [step] * 256
    kept_apart = dict(zip((2, 4, 8, 16), block_orders.LANES))

    def row(values):
        return [values.get(column, 0.0) for column in range(256)]

    def apart(gap):
        """Large, small, then `gap` columns further minus large, small."""
        return row({0: far, 1: 1.0, gap: -far, gap + 1: 1.0})

    def word(value):
        return f"{bits(value):08x}"

    # One 32-bit step, and what the product of two values one step over 1 adds to it.
    one_step_under, kept = 2.0 ** -23, 2.0 ** -23 + 2.0 ** -46
    cases = [
        # In order the first small value is lost and the second stays; from the last, or
        # two by two, both are lost.
        (ones, apart(2), 1.0, {block_orders.reverse: 0.0, block_orders.pairs: 0.0}),
        # Large, minus large, small: from the last the small value is lost; two by two
        # the large ones cancel first and it stays. Review of pull request 24: before
        # this sum, each of the two ways passed for the other.
        (ones, row({0: far, 1: -far, 2: 1.0}), 1.0, {block_orders.reverse: 0.0, block_orders.pairs: 1.0}),
        # 2^30 + 1 has 31 digits: a 32-bit sum loses the 1.
        (ones, row({0: near, 1: 1.0, 2: -near}), 1.0, {block_orders.narrow_sum: 0.0}),
        # (1 + 2^-23)^2 - (1 + 2^-23): rounded to 32 bits, the product loses its 2^-46.
        # A sum for each group adds rounded products, as the definition does.
        (steps, row({0: step, 1: -1.0}), one_step_under,
         {block_orders.wide_products: kept, block_orders.factored: kept, block_orders.by_groups: one_step_under}),
        # A group is 128 weights. 64 columns further is the same group: as in order.
        (ones, row({0: 1.0, 64: far, 65: -far, 66: 1.0}), 1.0,
         {block_orders.factored: 1.0, block_orders.by_groups: 1.0}),
        # 128 columns further is the next group: its sum keeps the small value. Products
        # kept in 64 bits are still added in order, and lose it.
        (ones, row({0: 1.0, 128: far, 129: -far, 130: 1.0}), 1.0,
         {block_orders.factored: 2.0, block_orders.by_groups: 2.0, block_orders.wide_products: 1.0}),
    ]
    # Sums kept apart keep both small values when the two large ones fall in the same
    # sum: when the count of sums divides the gap. Counts and gaps are powers of two.
    cases += [(ones, apart(gap), 1.0, {way: 2.0 if count <= gap else 1.0 for count, way in kept_apart.items()})
              for gap in (2, 4, 8, 16)]
    # No way passes for another: each gives, on one sum at least, another word than the
    # one written for the other. Before the review of pull request 24, four did.
    ways = sorted({way for *_, expected in cases for way in expected}, key=lambda way: way.__name__)
    assert len(ways) == 10
    for way in ways:
        for other in ways + [attention_mirror.dot]:
            if other is not way and all(word(other(weights, values)) == word(expected[way])
                                        for weights, values, _, expected in cases if way in expected):
                problems.append(f"{other.__name__} passes every sum made by hand for {way.__name__}")
    held = 0
    for weights, values, defined, expected in cases:
        must("the definition, on a sum made by hand", word(attention_mirror.dot(weights, values)), word(defined))
        for way, value in expected.items():
            held += 1
            must(f"{way.__name__}, on a sum made by hand", word(way(weights, values)), word(value))
    return held


def order_cases(views):
    """Each row made for it tells the sum of products from the other ways to add, and a
    mirror that adds another way writes no record."""
    tokens = views[model_block.TOKENS_TABLE]
    (rows, cols), weights = tokens
    written = block_orders.written_rows(tokens, model_block.require)
    # The row of the table that the written rows were made for.
    (first, made), = [(weights[start:start + cols], block_orders.made_for(weights[start:start + cols]))
                      for start in range(0, rows * cols, cols)
                      if [(name, row) for name, row, _ in block_orders.made_for(weights[start:start + cols])] == written][:1]
    assert [name for name, _, _ in made] == ["order", "sum", "rounding", "lanes", "groups"]
    told = 0
    for name, row, ways in made:
        defined = attention_mirror.dot(first, row)
        for way in ways:
            told += 1
            if bits(way(first, row)) == bits(defined):
                problems.append(f"the row `{name}` gives the same word with {way.__name__}")
    ways = (block_orders.narrow_sum, block_orders.wide_products, block_orders.factored,
            block_orders.reverse, block_orders.pairs, block_orders.by_groups) + block_orders.LANES
    assert [way.__name__ for way in block_orders.LANES] == ["lanes_2", "lanes_4", "lanes_8", "lanes_16"]
    assert told == len(ways)
    for way in ways:
        found = with_patch(attention_mirror, "dot", way, model_block.product_lines, {model_block.TOKENS_TABLE: tokens}, {})
        must_start(f"a mirror that adds as {way.__name__}", found, "block oracle: ")
    lines = answer(model_block.product_lines, {model_block.TOKENS_TABLE: tokens}, {})
    if isinstance(lines, str) or len(lines) != 6:
        problems.append(f"the product lines of the table of tokens: {str(lines)[:120]}")
    # A table of zeros: every way gives zero, and no row can be made.
    nothing = ((rows, cols), [0.0] * (rows * cols))
    must("a table whose rows tell nothing apart", answer(block_orders.written_rows, nothing, model_block.require),
         PREFIX + "no row of the table tells the sum of products from the other ways to add")
    return told, len(ways), way_cases()


# A block small enough for every check to be run many times: a width of 8, a feed-forward
# of 6, 2 heads of queries on 1 head of keys, with the positions of the small model.
SIZES = {"attn_norm": 8, "attn_q": (128, 8), "attn_k": (64, 8), "attn_v": (64, 8), "attn_q_norm": 64,
         "attn_k_norm": 64, "attn_output": (8, 128), "ffn_norm": 8, "ffn_gate": (6, 8), "ffn_up": (6, 8),
         "ffn_down": (8, 6)}
REFUSED_BY = {"normalized": "operator oracle: rms_norm", "queries": "block oracle: queries: row 127 is ",
              "key": "block oracle: key: row 63 is ", "value": "block oracle: value: row 63 is ",
              "table": "position oracle: table", "queries_normalized": "operator oracle: rms_norm",
              "queries_turned": "position oracle: rotate", "key_normalized": "operator oracle: rms_norm",
              "key_turned": "position oracle: rotate", "mixed": "attention oracle: value 63 of head 1",
              "attention": "block oracle: attention: row 7 is ", "middle": "operator oracle: add",
              "feed_normalized": "operator oracle: rms_norm", "gate": "block oracle: gate: row 5 is ",
              "up": "block oracle: up: row 5 is ", "activated": "operator oracle: swiglu",
              "feed_forward": "block oracle: feed-forward: row 7 is ", "state": "operator oracle: add"}
# Held within a stated distance, not to the word: the normalizations and the gated
# activation. A doubled value does not pass their checks; a mirror whose normalization
# or whose activation is one step away does.
BY_DISTANCE = ("normalized", "queries_normalized", "key_normalized", "feed_normalized", "activated")
ONE_STEP_PASSES = ("rms_norm", "swiglu")


def small_block(figures):
    weights = {}
    for place, (name, size) in enumerate(SIZES.items()):
        count = size if isinstance(size, int) else size[0] * size[1]
        values = uniform(count, 0x6000 + place, -1.5, 1.5)
        weights[name] = values if isinstance(size, int) else (size, values)
    return weights, block_mirror.Figures(8, 6, figures.epsilon, attention_mirror.plan(2, 1, 64), figures.rotary)


def step_cases(figures, power, slower):
    """Each of the eighteen results of a step, wrong in its last value, is refused by the
    check of its own operation; so is a step made with the weights, the rows, the state
    or the position of another."""
    weights, small = small_block(figures)
    assert block_mirror.Step._fields == tuple(REFUSED_BY) and block_mirror.working_len(small, 3) == 3 * 8 + 2 * 128 + 2 * 64 + 2 * 6 + 3
    states = [uniform(8, 0x7000 + token, -2.0, 2.0) for token in range(3)]
    keys, values = [], []
    for token, position in ((0, 0), (1, 5)):
        found = block_mirror.step(weights, small, position, states[token], keys, values)
        keys, values = keys + found.key_turned, values + found.value
    found = block_mirror.step(weights, small, 9, states[2], keys, values)

    def check(step, own=weights, position=9, state=states[2], seen=(keys, values)):
        return answer(block_exact.check_step, own, small, power, slower, position, state, seen[0], seen[1], step)

    right = check(found)
    if isinstance(right, str):
        problems.append(f"the step of the mirror: {right}")
    elif set(right) != {"rms_norm", "product", "rotate", "score", "softmax", "mix", "add", "swiglu"}:
        problems.append(f"the distances of a step: {sorted(right)}")
    for name, start in REFUSED_BY.items():
        change = (lambda y: 2 * y) if name in BY_DISTANCE else one_step
        must_start(f"a step whose `{name}` is wrong in its last value",
                   check(found._replace(**{name: moved(getattr(found, name), -1, change)})), start)
        must_start(f"a step whose `{name}` is one value short", check(found._replace(**{name: getattr(found, name)[:-1]})),
                   start.split(": row")[0].split(" value 63")[0])
    for name in ONE_STEP_PASSES:
        # The stated limit: a whole step made by a mirror whose operation is one step
        # away in its last value passes the exact checks, and twice the value does not.
        real = getattr(block_mirror, name)
        for change, passes in ((one_step, True), (lambda y: 2 * y, False)):
            other = with_patch(block_mirror, name, lambda *given: moved(real(*given), -1, change),
                               block_mirror.step, weights, small, 9, states[2], keys, values)
            refusal = check(other)
            if passes and isinstance(refusal, str):
                problems.append(f"a mirror whose {name} is one step away is refused: the page says that it passes: {refusal}")
            if not passes:
                must_start(f"a mirror whose {name} gives twice its last value", refusal, f"operator oracle: {name}")

    def swapped(first, second):
        return {**weights, first: weights[second], second: weights[first]}

    others = [("the gains of queries and of keys exchanged", swapped("attn_q_norm", "attn_k_norm"), "operator oracle: rms_norm"),
              ("the gains of the two normalizations exchanged", swapped("attn_norm", "ffn_norm"), "operator oracle: rms_norm"),
              ("the tables of keys and of values exchanged", swapped("attn_k", "attn_v"), "block oracle: key: row 0 is "),
              ("the tables of the gate and of the widening exchanged", swapped("ffn_gate", "ffn_up"), "block oracle: gate: row 0 is ")]
    for what, own, start in others:
        must_start(f"a step made with {what}", check(block_mirror.step(own, small, 9, states[2], keys, values)), start)
    half = len(keys) // 2
    must_start("a step that saw the keys of the two tokens in the other order, not their values",
               check(block_mirror.step(weights, small, 9, states[2], keys[half:] + keys[:half], values)),
               "attention oracle: ")
    must_start("a step that saw one token only",
               check(block_mirror.step(weights, small, 9, states[2], keys[half:], values[half:])), "attention oracle: ")
    must_start("a step made at another position", check(block_mirror.step(weights, small, 10, states[2], keys, values)),
               "position oracle: table")
    must_start("a step made from another state", check(block_mirror.step(weights, small, 9, states[1], keys, values)),
               "operator oracle: rms_norm")

    # The scores: a normalization, then the product by the table of tokens.
    tokens, gains = ((5, 8), uniform(40, 0x8000, -1.5, 1.5)), weights["attn_norm"]
    normalized, result = block_mirror.scores(tokens, gains, small.epsilon, found.state)

    def check_scores(first, second):
        return answer(block_exact.check_scores, tokens, gains, small.epsilon, found.state, first, second)

    if isinstance(check_scores(normalized, result), str):
        problems.append(f"the scores of the mirror: {check_scores(normalized, result)}")
    must_start("scores from a normalization doubled in its last value",
               check_scores(moved(normalized, -1, lambda y: 2 * y), result), "operator oracle: rms_norm")
    must_start("scores wrong in the last one", check_scores(normalized, moved(result, -1, one_step)),
               "block oracle: scores: row 4 is ")
    must_start("scores that are one short", check_scores(normalized, result[:-1]), "block oracle: scores: 4 results")
    must("a step from a state of another length", answer(block_mirror.step, weights, small, 9, states[2][:-1], keys, values),
         "Refused: InvalidLength")
    # A state of twice the width is two rows for a normalization: only the mirror of the
    # block refuses its length, and before it looks at a value that is no number.
    twice = moved(states[2] + states[2], -1, lambda x: INFINITY * 0.0)
    must("a step from a state of twice the width, whose last value is no number",
         answer(block_mirror.step, weights, small, 9, twice, keys, values), "Refused: InvalidLength")
    must("scores from a state of twice the width, whose last value is no number",
         answer(block_mirror.scores, tokens, gains, small.epsilon, twice), "Refused: InvalidLength")
    return 2 * len(REFUSED_BY), len(ONE_STEP_PASSES), len(others) + 4, 3


def script_cases(views, figures, blocks, power, slower):
    """Through the script: a wrong result of a mirror, or a refusal, gives no line."""
    real_step = block_mirror.step

    def wrong_state(*arguments):
        found = real_step(*arguments)
        return found._replace(state=moved(found.state, -1, one_step))

    def refusing(*arguments):
        raise Refused("NonFiniteOutput")

    real_scores, real_product, calls = block_mirror.scores, block_mirror.product, []

    def other_epsilon(tokens, gains, epsilon, state):
        return real_scores(tokens, gains, epsilon / 10, state)

    def last_score_wrong(*arguments):
        normalized, result = real_scores(*arguments)
        return normalized, moved(result, -1, one_step)

    def first_product_wrong(*arguments):
        calls.append(arguments)
        return moved(real_product(*arguments), -1, one_step) if len(calls) == 1 else real_product(*arguments)

    # The scores of the row of a token, straight from the table, come first: there the
    # epsilon weighs, and scores made with a tenth of it are refused at once.
    for what, wrong, start in (("scores made with a tenth of the epsilon", other_epsilon, "operator oracle: rms_norm"),
                               ("scores wrong in the last one", last_score_wrong, "block oracle: scores: row 4 is ")):
        must_start(what, with_patch(block_mirror, "scores", wrong, model_block.text_lines, views, figures, blocks, power, slower, {}),
                   start)
    # The product of a table by its drawn row is held too: the written rows are right here.
    tokens = {model_block.TOKENS_TABLE: views[model_block.TOKENS_TABLE]}
    must_start("a table whose product by its drawn row is wrong in the last value",
               with_patch(block_mirror, "product", first_product_wrong, model_block.product_lines, tokens, {}),
               f"block oracle: {model_block.TOKENS_TABLE}: row 4 is ")
    if len(calls) != 1:
        problems.append(f"a table whose product is wrong: the script went on for {len(calls)} products")
    must_start("a first step wrong in the last value of its state",
               with_patch(block_mirror, "step", wrong_state, model_block.text_lines, views, figures, blocks, power, slower, {}),
               "operator oracle: add")
    # The first product is refused: the script stops there, with the name of the refusal.
    must("a product that the mirror refuses", with_patch(block_mirror, "product", refusing, model_block.lines),
         PREFIX + "a step of the small model is refused: NonFiniteOutput")
    recorded = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    again = [line for line in recorded if line.startswith("step\t")][-1:]
    must("two steps with the same state", answer(model_block.distinct, recorded + again),
         PREFIX + "two results hold the same values")
    if answer(model_block.distinct, recorded) is not None:
        problems.append("the results of the record are refused as not distinct")
    return 6


def history_cases(views, figures):
    """What a token sees of those before it, on the second token of the text in front of
    block 0: the same weights, token, position and state, once with the rows that the
    first token left and once with none. The two states differ. Each is the one of the
    committed record, which the Rust test of B03 builds with the engine, and the state of
    the token alone follows from what it hears: its own value. Then what `distinct`
    holds of it, and what it does not. Review of pull request 24."""
    (_, cols), weights = views[model_block.TOKENS_TABLE]
    own = {short: views[f"blk.0.{short}.weight"] for short in model_block.IN_A_BLOCK}
    recorded = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    assert "text\ttokens=4,0,2\tpositions=0,3,11" in recorded

    def words(values):
        return [bits(value) for value in values]

    def row(token):
        return weights[token * cols:(token + 1) * cols]

    def with_state(start, state):
        """The record, with another state in the line that starts so."""
        (place, line), = [(place, line) for place, line in enumerate(recorded) if line.startswith(start + "\t")]
        fields = [f"state=fnv:{fingerprint(state):016x}" if field.startswith("state=") else field
                  for field in line.split("\t")]
        return place + 1, recorded[:place] + ["\t".join(fields)] + recorded[place + 1:]

    first = block_mirror.step(own, figures, 0, row(4), [], [])
    seeing = block_mirror.step(own, figures, 3, row(0), first.key_turned, first.value)
    alone = block_mirror.step(own, figures, 3, row(0), [], [])
    if words(seeing.state) == words(alone.state):
        problems.append("the second token leaves block 0 with the same state whether it sees the first or not")
    # What it leaves for the tokens after it does not depend on what it saw.
    if (words(seeing.key_turned), words(seeing.value)) != (words(alone.key_turned), words(alone.value)):
        problems.append("the key or the value of the second token depends on the rows that it sees")
    second, lone = "step\tblock=0\ttoken=0\tposition=3\tvisible=2", "alone\tblock=0\ttoken=0\tposition=3\tvisible=1"
    for what, line in (("seeing the first", second + model_block.prints(seeing)),
                       ("alone", f"{lone}\tstate=fnv:{fingerprint(alone.state):016x}")):
        if line not in recorded:
            problems.append(f"the second token {what}: the committed record has no line `{line}`")
    # By hand: a token that sees none has one share, 1, so each head hears the value of
    # its group of keys, word for word. Seeing the first token, it hears something else.
    heads = figures.heads
    group = heads.heads // heads.kv_heads
    own_value = [alone.value[head // group * heads.head + place] for head in range(heads.heads) for place in range(heads.head)]
    if words(alone.mixed) != words(own_value):
        problems.append("a token that sees none does not hear its own value, word for word")
    if words(seeing.mixed) == words(own_value):
        problems.append("the second token hears its own value only, though it sees the first")
    # `distinct` refuses the record of a second token that saw nothing: the `alone` line
    # holds that state already.
    _, forgot = with_state(second, alone.state)
    must("a record whose second token saw nothing of the first", answer(model_block.distinct, forgot),
         PREFIX + "two results hold the same values")
    # It sees nothing else of what a token saw: the third token seeing the first only is
    # a record of distinct results. The comparison with the committed record refuses it.
    partly = block_mirror.step(own, figures, 11, row(2), first.key_turned, first.value)
    number, short = with_state("step\tblock=0\ttoken=2\tposition=11\tvisible=3", partly.state)
    if short == recorded:
        problems.append("the third token leaves block 0 with the same state whether it sees one token or two")
    if answer(model_block.distinct, short) is not None:
        problems.append("a record whose third token saw the first only is refused as not distinct: the page says that it is not")
    must_start("a record whose third token saw the first only, against the committed record",
               model_weights.problem(short, recorded), f"line {number} differs: ")

    # A position becomes a 32-bit float before its angles: 2^24 and 2^24 + 1 are the
    # same float and share a table; one place before and one after have their own.
    def table(position):
        return words(position_mirror.table(figures.rotary, position))

    limit = 1 << 24
    if not (table(limit) == table(limit + 1) != table(limit + 2) and table(limit - 1) != table(limit)):
        problems.append("the tables of the positions around 2^24 are not shared as docs/POSITIONS.md says")
    return 2, 2


def record_cases(work, fresh):
    """The record: written byte for byte, each line held, read once and never written
    by a check."""
    recorded = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    assert fresh == recorded
    if len(recorded) != 38:
        problems.append(f"the record holds {len(recorded)} lines, not 38")
    assert recorded[0] == read_lines(WEIGHTS_RECORD)[3], "the file is the one of the record of the weights"
    for number, line in enumerate(recorded, start=1):
        other = [line + "0" if theirs is line else theirs for theirs in recorded]
        found = model_weights.problem(recorded, other)
        if not (found and found.startswith(f"line {number} differs: ")):
            problems.append(f"line {number} altered: {found}")
    must("a record one line short", model_weights.problem(recorded, recorded[:-1]), "37 lines, computed 38")
    must("a record one line longer", model_weights.problem(recorded, recorded + recorded[-1:]), "39 lines, computed 38")

    # The command, with the lines already computed: a check compares and writes nothing.
    record, real_lines, real_arguments = work / "record.tsv", model_block.lines, sys.argv
    with (work / "long.tsv").open("wb") as long:
        long.truncate(256 << 20)
    model_block.lines = lambda: (fresh, {})
    try:
        for what, text, expected in (("the record", RECORDED, None),
                                     ("a record altered in its last line", RECORDED[:-1] + "0\n",
                                      f"{PREFIX}{record}: line 38 differs: ")):
            record.write_text(text, encoding="utf-8")
            sys.argv = ["model_block.py", "--check", str(record)]
            with redirect_stdout(StringIO()):
                found = answer(model_block.main)
            if (found is not None) if expected is None else not str(found).startswith(expected):
                problems.append(f"a check of {what}: {found}")
            if record.read_text(encoding="utf-8") != text:
                problems.append(f"a check of {what} wrote the record")
        # The record is opened once: replaced by an altered one as soon as it is opened,
        # it is still found identical.
        record.write_text(RECORDED, encoding="utf-8")
        (work / "replacement.tsv").write_text(RECORDED[:-1] + "0\n", encoding="utf-8")
        opened, real_open = [], Path.open

        def counted(self, *arguments, **named):
            stream = real_open(self, *arguments, **named)
            if self == record:
                opened.append(arguments)
                if len(opened) == 1:
                    os.replace(work / "replacement.tsv", record)
            return stream

        Path.open = counted
        try:
            with redirect_stdout(StringIO()):
                found = answer(model_block.main)
        finally:
            Path.open = real_open
        if found is not None or len(opened) != 1:
            problems.append(f"a record replaced once opened: opened {len(opened)} times, answered: {found}")
        # A file that cannot be a record is refused before anything is computed.
        computed = []
        model_block.lines = lambda: computed.append("lines") or (fresh, {})
        sys.argv = ["model_block.py", "--check", str(work / "long.tsv")]
        found = answer(model_block.main)
        if not (isinstance(found, str) and found.endswith("longer than 1048576 bytes")) or computed:
            problems.append(f"a check of a file far too long: computed {len(computed)} times, answered: {found}")
    finally:
        model_block.lines, sys.argv = real_lines, real_arguments

    # Without a computation: both actions at once, a manifest on the command line, and a
    # file far too long are refused at once, and the record keeps its bytes.
    before = record.read_bytes()
    commands = ((("--check", record, "--write", record), "not allowed with argument", None),
                (("--write", record, "--check", record), "not allowed with argument", None),
                (("--manifest", BONSAI, "--check", record), "unrecognized arguments: --manifest", None),
                (("--manifest", BONSAI, "--write", record), "unrecognized arguments: --manifest", None),
                (("--check", work / "long.tsv"), "longer than 1048576 bytes", LONG_FILE_LIMIT))
    for arguments, message, limit in commands:
        refused = run(*arguments, limit=limit)
        if refused.returncode == 0 or message not in refused.stderr or refused.stdout:
            problems.append(f"{arguments[0]} {arguments[2:3]}: exit {refused.returncode}, {refused.stderr.strip()[-120:]}")
        if record.read_bytes() != before:
            problems.append(f"{arguments[0]} {arguments[2:3]}: the record was written")
    return len(recorded) + 2, 2, len(commands)


def ceiling_case():
    """The manifest of the pinned model, with little memory: refused in words by the
    limit of the script of the weights, before anything of its file is held."""
    code = ("import sys; sys.path.insert(0, sys.argv[1]); from pathlib import Path; import model_block; "
            "model_block.lines(Path(sys.argv[2]))")
    refused = run(SCRIPTS, BONSAI, limit=PINNED_LIMIT, code=code)
    if refused.returncode == 0 or refused.stdout or refused.stderr.strip() != TOO_LARGE:
        problems.append(f"the pinned manifest under {PINNED_LIMIT} MiB: exit {refused.returncode}, "
                        f"{refused.stderr.strip()[-120:]}")
    # The working row of the pinned model, from its record: 22,784 values and one per
    # visible token.
    pinned, _, _, _ = model_block.figures_of(read_lines(PINNED_RECORD))
    for visible, values in ((1, 22_785), (512, 23_296)):
        must(f"the working row of the pinned model for {visible} visible tokens",
             block_mirror.working_len(pinned, visible), values)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    counts = [whole_number_cases(), product_cases()]
    record, _, _, _, held = model_weights.small_model(model_block.MANIFEST)
    assert record == model_configuration.lines(model_block.MANIFEST)
    views = {name: values if shape is None else (shape, values) for name, shape, values, _ in held}
    figures, blocks, power, slower = model_block.figures_of(record)
    assert (figures.width, figures.feed_forward, blocks, figures.heads[:3]) == (256, 512, 2, (6, 2, 64))
    counts += [order_cases(views), step_cases(figures, power, slower),
               script_cases(views, figures, blocks, power, slower)]
    history = history_cases(views, figures)
    ceiling_case()

    # The whole script, once: it writes the committed record again, byte for byte.
    written = run("--write", work / "written.tsv")
    assert written.returncode == 0, written
    must("what the script says once the record is written", written.stdout,
         f"Block of the small model written: 38 lines. {DISTANCES}\n")
    if (work / "written.tsv").read_bytes() != RECORD.read_bytes():
        problems.append("the script does not write the committed record")
    fresh = [line for line in (work / "written.tsv").read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    counts.append(record_cases(work, fresh))

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"model_block.py: the record written again byte for byte; {counts[0][0]} sums on whole numbers give "
      f"the words of the check on fractions and {counts[0][1]} leave the range for both; {counts[1]} wrong "
      f"products refused; {counts[2][0]} other ways to add told apart by the written rows, held to "
      f"{counts[2][2]} sums made by hand, and {counts[2][1]} mirrors that add another way refused; "
      f"{counts[3][0]} wrong results of a step refused, each by the "
      f"check of its operation, {counts[3][1]} operations whose mirror passes one step away and not at "
      f"twice the value, {counts[3][2]} steps made with the weights, rows, position or state of another "
      f"refused, {counts[3][3]} wrong scores refused; "
      f"{counts[4]} wrong answers of the mirror give no record; the second token leaves a block with "
      f"{history[0]} states, with and without the first, each as recorded, and of {history[1]} records where a "
      f"token saw too little the one where it saw nothing is refused as not distinct; "
      f"{counts[5][0]} altered records refused, "
      f"{counts[5][1]} checks write nothing, the record opened once, {counts[5][2]} commands refused at once; the manifest of the "
      f"pinned model refused under {PINNED_LIMIT} MiB.")
