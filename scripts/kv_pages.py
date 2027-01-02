"""Closed pages of the KV cache, coded and read a second time without any Rust code.

A page is 128 keys, or values, of one head. It keeps their mean, then each row apart from it,
mixed by a matrix, or without a file (kv_mix.py), as levels of a code of 4 or of 2 bits under
one scale. Products are rounded to 32 bits and added in 64, as the engine does, so the words are
those of the engine.
"""
import math
import random

from kv_levels import WIDTHS, levels
from kv_mix import mix
from kv_sixteen_bits import opened, rounded
from operator_float32 import bits, div, sub, to_f32

PAGE = 128
# Added to the mean square of a row, so that a row of zeros has a spread.
FLOOR = 1e-30
SEED = 20270101
SHORT, LONG = 8, 16
LARGEST = 65504.0
# The first tokens of a text are read elsewhere, exact.
SKIPPED = 4
# The heads of the models, whose mix no file gives.
SIGNED = (128, 256)


def wide(first, second):
    """32-bit products added in order in 64 bits."""
    total = 0.0
    for x, y in zip(first, second):
        total += to_f32(x * y)
    return total


def added(values):
    """In order: the `sum` of a recent Python corrects its rounding, which the engine does not."""
    total = 0.0
    for value in values:
        total += value
    return total


def times(matrix, row):
    return [to_f32(wide(line, row)) for line in matrix]


def stored(value):
    """A 32-bit value, read back from its 16 bits."""
    return opened(rounded(value))


class Page:
    def __init__(self, rows, matrix, width):
        self.cuts, self.sizes = levels(width)
        self.width = width
        self.mean = [stored(to_f32(added(column) / PAGE)) for column in zip(*rows)]
        self.codes, self.scales = [], []
        for row in rows:
            apart = [sub(x, mean) for x, mean in zip(row, self.mean)]
            mixed = mix(apart) if matrix is None else times(matrix, apart)
            square = wide(mixed, mixed) / len(row) + FLOOR
            spread = to_f32(math.sqrt(to_f32(square)))
            codes = [self.code(number, spread) for number in mixed]
            named = [self.level(code) for code in codes]
            self.codes.append(codes)
            self.scales.append(stored(to_f32(wide(named, mixed) / wide(named, named))))

    def code(self, number, spread):
        size = div(abs(number), spread)
        rank = sum(cut < size for cut in self.cuts)
        return rank + (len(self.sizes) if number < 0 else 0)

    def level(self, code):
        size = self.sizes[code % len(self.sizes)]
        return size if code < len(self.sizes) else -size

    def words(self):
        """The mean, the scales, then the codes, the first number of a word in its low bits."""
        halves = [rounded(value) for value in self.mean + self.scales]
        packed = [(halves, 16), ([code for row in self.codes for code in row], self.width)]
        for numbers, width in packed:
            each = 32 // width
            for start in range(0, len(numbers), each):
                few = numbers[start:start + each]
                yield sum(number << place * width for place, number in enumerate(few))


def scores(pages, query, turned):
    for page in pages:
        shift = wide(page.mean, query)
        for codes, scale in zip(page.codes, page.scales):
            along = wide([page.level(code) for code in codes], turned)
            yield to_f32(scale * along + shift)


def gathered(pages, shares, inverse):
    """Each row times its share: the levels brought back once, then the means."""
    rows = [(page, *row) for page in pages for row in zip(page.codes, page.scales)]
    weights = [to_f32(share * scale) for share, (_, _, scale) in zip(shares, rows)]
    named = [[page.level(code) for code in codes] for page, codes, _ in rows]
    back = times(inverse, [to_f32(wide(weights, column)) for column in zip(*named)])
    for at, total in enumerate(back):
        for start, page in zip(range(0, len(shares), PAGE), pages):
            total += added(shares[start:start + PAGE]) * page.mean[at]
        yield to_f32(total)


def inverted(matrix):
    """The inverse in 64 bits, by rows, the largest pivot first."""
    size = len(matrix)
    rows = [row + [float(at == place) for at in range(size)] for place, row in enumerate(matrix)]
    for step in range(size):
        best = max(range(step, size), key=lambda at: abs(rows[at][step]))
        rows[step], rows[best] = rows[best], rows[step]
        rows[step] = [value / rows[step][step] for value in rows[step]]
        for at in range(size):
            if at != step:
                less = rows[at][step]
                rows[at] = [x - less * y for x, y in zip(rows[at], rows[step])]
    return [row[size:] for row in rows]


def unmixing(size):
    """The inverse of the mix that no file gives, by rows: row j is the mix of the unit j."""
    return [mix([float(at == place) for at in range(size)]) for place in range(size)]


def drawn(draw, head, spread=1.0):
    return [to_f32(draw.gauss(0.0, spread)) for _ in range(head)]


def pages_of(draw):
    """Rows of 16-bit numbers: of one size, one number far from the others, one row again and
    again, the largest numbers, and a longer head."""
    far = [6.0 if at == 1 else 0.02 for at in range(SHORT)]
    row = drawn(draw, SHORT)
    return {
        "even": [drawn(draw, SHORT) for _ in range(PAGE)],
        "far": [[x * y + y for x, y in zip(drawn(draw, SHORT), far)] for _ in range(PAGE)],
        "same": [row] * PAGE,
        "large": [[draw.choice((-LARGEST, LARGEST)) for _ in range(SHORT)] for _ in range(PAGE)],
        "long": [drawn(draw, LONG, 0.1) for _ in range(PAGE)],
    }


def hexadecimal(values):
    return "".join(f"{bits(value):08x}" for value in values)


def lines():
    draw, mixes = random.Random(SEED), {}
    for head in (SHORT, LONG):
        matrix = [drawn(draw, head, 0.3) for _ in range(head)]
        inverse = [[to_f32(value) for value in row] for row in inverted(matrix)]
        mixes[head] = matrix, inverse
        yield f"mix\t{head}\t{hexadecimal(sum(matrix, []))}\t{hexadecimal(sum(inverse, []))}"
    texts = {name: [[stored(value) for value in row] for row in rows]
             for name, rows in pages_of(draw).items()}
    for name, rows in texts.items():
        halves = "".join(f"{rounded(value):04x}" for row in rows for value in row)
        yield f"rows\t{name}\t{len(rows[0])}\t{halves}"
    for width in WIDTHS:
        closed = {name: Page(rows, mixes[len(rows[0])][0], width) for name, rows in texts.items()}
        for name, page in closed.items():
            yield f"page\t{name}\t{width}\t{''.join(f'{word:08x}' for word in page.words())}"
        for names, skipped in ((["even", "far", "same"], SKIPPED), (["long"], 0)):
            pages = [closed[name] for name in names]
            head = len(pages[0].mean)
            query, inverse = drawn(draw, head), mixes[head][1]
            turned = times(list(zip(*inverse)), query)
            parts = [math.exp(draw.gauss(0.0, 1.0)) for _ in range(len(pages) * PAGE)]
            whole = added(parts)
            shares = [to_f32(part / whole) for part in parts]
            read = list(scores(pages, query, turned))[skipped:]
            unread = [0.0] * skipped + shares[skipped:]
            rows = [query, turned, shares, read, list(gathered(pages, unread, inverse))]
            listed = "\t".join(hexadecimal(row) for row in rows)
            yield f"read\t{width}\t{','.join(names)}\t{skipped}\t{listed}"
    for head in SIGNED:
        row = drawn(draw, head)
        yield f"signs\t{head}\t{hexadecimal(row)}\t{hexadecimal(mix(row))}"
