"""The mix of a head of the KV cache that no file gives, written a second time without any Rust
code: each number takes its sign, then the normalized Walsh-Hadamard matrix turns the head. Every
operation is rounded to 32 bits, in the order of the engine, so the words are those of the engine.
"""
from operator_float32 import add, div, mul, sub
from operator_mirror import sqrt_f32

# The signs of numpy.random.default_rng(11).choice([-1, 1], d), drawn as in the trial that
# judged the format: bit i of word i // 32 is 1 for a minus.
WORD = 32
MINUS = (0x6960A78B, 0xA8229C05, 0xA1BE8CF3, 0xF7BB5E37,
         0xE63A9868, 0x156B8A97, 0xACB91B30, 0xF74BDBD2)


def signed(row):
    return [-value if MINUS[at // WORD] >> at % WORD & 1 else value for at, value in enumerate(row)]


def walsh(row):
    """The matrix by sums and differences, then one scale."""
    out, step = list(row), 1
    while step < len(out):
        for start in range(0, len(out), 2 * step):
            for at in range(start, start + step):
                out[at], out[at + step] = add(out[at], out[at + step]), sub(out[at], out[at + step])
        step *= 2
    scale = div(1.0, sqrt_f32(len(out)))
    return [mul(value, scale) for value in out]


def mix(row):
    """A row, or a query, in the axes of the codes."""
    return walsh(signed(row))


def back(row):
    """The way back: the matrix, then the signs."""
    return signed(walsh(row))
