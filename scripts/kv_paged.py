"""Texts longer than a page through the small models, with their keys and values in pages.

The dense model goes through block_mirror.py in 32 bits, as the engine: the same words. A hybrid
one goes through hybrid_steps.py in 64 bits, which the engine follows within a bound; there a
closed row is put back in the list of the keys as its code gives it. No Rust code.
"""
import copy
from concurrent.futures import ProcessPoolExecutor
from functools import partial

import attention_mirror
import block_mirror
import hybrid_small
import model_block
import model_weights
from hybrid_model import Model
from hybrid_steps import Session
from kv_levels import WIDTHS
from kv_pages import PAGE, SKIPPED, Page, gathered, scores, stored, times, unmixing, wide
from kv_sessions import GENERATED, continued
from operator_float32 import MASK64, bits, mul, to_f32
from operator_mirror import softmax
from operator_oracle import field

# The tokens given to each model: the dense one and `a` close one page, `b` closes two.
LENGTHS = {"dense": PAGE + 5, "a": PAGE + 3, "b": 2 * PAGE + 4}
# What a text gives is recorded for the token that fills a page, and for a few after it.
AFTER = 5
SIGNS, GAINS, STEP, PRIME = (1, -1), 3, 17, 251


def text_of(model, vocabulary):
    return [place * STEP % PRIME % vocabulary for place in range(LENGTHS[model])]


def recorded(tokens):
    return [place for place in range(PAGE - 1, tokens) if (place + 1) % PAGE <= AFTER]


def words_print(words):
    """The fingerprint of operator_float32.py, on words that are not floats."""
    state = 0xCBF29CE484222325
    for word in words:
        state = ((state ^ word) * 0x100000001B3) & MASK64
    return f"fnv:{state:016x}"


def mix(place, size):
    """The mix of the head at `place`, and its inverse: signs of Hadamard times powers of two,
    which no rounding touches, and which are not those of the next head."""
    gains = [2.0 ** ((at + place) % GAINS - 1) for at in range(size)]
    sign = lambda row, at: SIGNS[bin(row & at).count("1") % 2]
    matrix = [[sign(row, at) * gains[at] / size for at in range(size)] for row in range(size)]
    return matrix, [[sign(row, at) / gains[at] for row in range(size)] for at in range(size)]


class Paged:
    """The keys, or the values, of one head of one block."""

    def __init__(self, place, size, signed=False):
        self.matrix, self.inverse = (None, unmixing(size)) if signed else mix(place, size)
        self.rows, self.pages = [], []

    def close(self, width):
        self.pages.append(Page(self.rows[-PAGE:], self.matrix, width))

    def scores(self, query):
        end = len(self.pages) * PAGE
        old = list(scores(self.pages, query, times(list(zip(*self.inverse)), query)))
        exact = [attention_mirror.dot(row, query) for row in self.rows]
        return exact[:min(SKIPPED, end)] + old[SKIPPED:] + exact[end:]

    def gathered(self, shares):
        """The closed pages, then the first tokens and the page that fills, in 16 bits."""
        end, columns = len(self.pages) * PAGE, list(zip(*self.rows))
        first = min(SKIPPED, end)
        old = [0.0] * first + shares[first:end]
        from_pages = gathered(self.pages, old, self.inverse) if end else [0.0] * len(columns)
        return [to_f32(total + wide(shares[:first], column) + wide(shares[end:], column[end:]))
                for total, column in zip(from_pages, columns)]


class Dense:
    """A text through the small dense model."""

    def __init__(self):
        record, _, _, _, held = model_weights.small_model(model_block.MANIFEST)
        self.figures, blocks, _, _ = model_block.figures_of(record)
        self.views = {name: values if shape is None else (shape, values)
                      for name, shape, values, _ in held}
        heads = self.figures.heads
        self.kept = [[[Paged((2 * block + side) * heads.kv_heads + head, heads.head)
                       for head in range(heads.kv_heads)] for side in range(2)]
                     for block in range(blocks)]
        self.tokens, self.seen, self.vocabulary = 0, [], self.views[model_block.TOKENS_TABLE][0][0]

    def attend(self, sides, queries, key, value):
        heads, out = self.figures.heads, []
        for side, row in zip(sides, (key, value)):
            for at, own in enumerate(side):
                own.rows.append([stored(x) for x in row[at * heads.head:(at + 1) * heads.head]])
        for head in range(heads.heads):
            query = queries[head * heads.head:(head + 1) * heads.head]
            group = attention_mirror.group_of(heads, head)
            found = sides[0][group].scores(query)
            out += sides[1][group].gathered(softmax([mul(x, heads.scale) for x in found]))
        return out

    def step(self, token):
        (_, cols), weights = tokens = self.views[model_block.TOKENS_TABLE]
        state = weights[token * cols:(token + 1) * cols]
        for block, sides in enumerate(self.kept):
            own = {short: self.views[f"blk.{block}.{short}.weight"]
                   for short in model_block.IN_A_BLOCK}
            attend = partial(self.attend, sides)
            state = block_mirror.step(own, self.figures, self.tokens, state, [], [], attend).state
        _, found = block_mirror.scores(tokens, self.views[model_block.OUTPUT_GAINS], self.figures.epsilon, state)
        self.tokens += 1
        self.seen.append((state, found))
        return found

    def close(self, width):
        for own in (head for sides in self.kept for side in sides for head in side):
            own.close(width)

    def lines(self, start):
        for place in recorded(self.tokens):
            state, row = self.seen[place]
            yield f"{start}\t{place}\t{words_print(map(bits, state))}\t{field(row)}"
        for block, sides in enumerate(self.kept):
            for index in range(self.tokens // PAGE):
                words = [word for side in sides for head in side for word in head.pages[index].words()]
                yield f"{start}\tpage\t{block}\t{index}\t{len(words)}\t{words_print(words)}"


class Hybrid(Session):
    def __init__(self, name):
        self.settings = hybrid_small.settings()[name]
        super().__init__(Model(hybrid_small.build(self.settings, name)), "float")
        self.tokens, self.vocabulary, self.signed = 0, self.settings["vocabulary"], False

    def stored(self, row):
        return [stored(to_f32(value)) for value in row]

    def step(self, token):
        self.tokens += 1
        return super().step(token)

    def close(self, width):
        """Each row of the last page but the first of the text, as its code gives it back."""
        heads = self.model.kv_heads
        for index, block in enumerate(sorted(self.keys)):
            for side, rows in enumerate((self.keys[block], self.values[block])):
                for head in range(heads):
                    own = Paged((2 * index + side) * heads + head, self.model.head, self.signed)
                    own.rows = [row[head] for row in rows[-PAGE:]]
                    own.close(width)
                    for token in range(SKIPPED if len(rows) == PAGE else 0, PAGE):
                        rows[len(rows) - PAGE + token][head] = self.decoded(own, token)

    @staticmethod
    def decoded(own, token):
        page, scale = own.pages[0], own.pages[0].scales[token]
        mixed = [scale * page.level(code) for code in page.codes[token]]
        return [sum(map(float.__mul__, row, mixed)) + mean
                for row, mean in zip(own.inverse, page.mean)]

    def lines(self, start):
        row, each = self.trace["last"], self.model.width
        for place in recorded(self.tokens):
            words = "".join(f"{bits(value):08x}" for value in row[place * each:(place + 1) * each])
            yield f"{start}\t{place}\t{words}"


def through(model, token):
    """One token, when another one is known to follow those held: a full page closes first."""
    if model.tokens and model.tokens % PAGE == 0:
        model.close(model.width)
    return model.step(token)


def paged(name):
    """The lines of a model: the first page is the same whatever the code that closes it."""
    model = Dense() if name == "dense" else Hybrid(name)
    text = text_of(name, model.vocabulary)
    for token in text[:PAGE]:
        model.step(token)
    found = [f"text\t{name}\t{','.join(map(str, text))}"]
    for code in [*map(str, WIDTHS), *(f"h{width}" for width in WIDTHS if name != "dense")]:
        own = copy.deepcopy(model)
        own.width, own.signed = int(code[-1]), code[0] == "h"
        found.append(f"chosen\t{name}\t{code}\t{continued(text[PAGE:], partial(through, own))}")
        found += [] if own.signed else own.lines(f"seen\t{name}\t{code}")
    return found


def lines():
    with ProcessPoolExecutor(len(LENGTHS)) as pool:
        for found in pool.map(paged, LENGTHS):
            yield from found
