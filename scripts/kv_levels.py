"""The levels of a code of 4 or of 2 bits, for numbers that follow a normal law.

They are those of Lloyd and Max: a level is the centre of its cell, and a cut is midway between
two levels. Found on a grid of 60,000 sizes, from an even start, as the trials that judged the
formats found them. Needs Python and nothing else; no Rust code.
"""
import math
from bisect import bisect_left
from itertools import accumulate

from operator_float32 import bits, to_f32

GRID, STEP = 60_000, 1e-4
ROUNDS = 1500
WIDTHS = (4, 2)


def levels(width):
    """The cuts between the sizes, then the sizes: one bit of the width is the sign."""
    sizes = [(place + 0.5) * STEP for place in range(GRID)]
    mass = [math.exp(-size * size / 2) for size in sizes]
    count = [0.0, *accumulate(mass)]
    moment = [0.0, *accumulate(part * size for part, size in zip(mass, sizes))]
    dense = list(accumulate(part ** (1 / 3) for part in mass))
    share = [part / dense[-1] for part in dense]
    cells = 1 << (width - 1)
    cuts = [sizes[bisect_left(share, cell / cells)] for cell in range(1, cells)]
    for _ in range(ROUNDS):
        edges = [0, *(bisect_left(sizes, cut) for cut in cuts), GRID]
        centres = [(moment[end] - moment[start]) / (count[end] - count[start])
                   for start, end in zip(edges, edges[1:])]
        cuts = [(low + high) / 2 for low, high in zip(centres, centres[1:])]
    return [to_f32(cut) for cut in cuts], [to_f32(centre) for centre in centres]


def lines():
    for width in WIDTHS:
        for name, row in zip(("cuts", "sizes"), levels(width)):
            yield f"{name}\t{width}\t{''.join(f'{bits(value):08x}' for value in row)}"
