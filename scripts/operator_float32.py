"""32-bit float arithmetic in plain Python, for the oracle of the row operators.

A Python float has 64 bits. A 32-bit operation is the 64-bit one, rounded once more
to 32 bits. For +, -, *, / and the square root, rounding twice gives what rounding
once gives, because 53 >= 2 * 24 + 2 (Figueroa, "When is double rounding innocuous?",
1995). Nothing here imports the Rust code or reads its output.
"""
import math
import struct

MASK64 = (1 << 64) - 1
CANONICAL_NAN = 0x7FC00000


def to_f32(value):
    """The nearest 32-bit float, ties to even, as a Python float. Overflow gives infinity."""
    try:
        return struct.unpack("<f", struct.pack("<f", value))[0]
    except OverflowError:
        return math.copysign(math.inf, value)


def bits(value):
    """The 32-bit word of a value; every NaN is written as one word."""
    if value != value:
        return CANONICAL_NAN
    return struct.unpack("<I", struct.pack("<f", value))[0]


def from_bits(word):
    return struct.unpack("<f", struct.pack("<I", word))[0]


def add(a, b):
    return to_f32(a + b)


def sub(a, b):
    return to_f32(a - b)


def mul(a, b):
    return to_f32(a * b)


def div(a, b):
    """Division as the processor does it: Python raises where IEEE 754 gives an infinity."""
    if b == 0.0:
        if a == 0.0 or a != a:
            return math.nan
        return math.copysign(math.inf, a) * math.copysign(1.0, b)
    return to_f32(a / b)


def fingerprint(values):
    """64 bits over the 32-bit words, in order: FNV-1a with one step per word."""
    state = 0xCBF29CE484222325
    for value in values:
        state = ((state ^ bits(value)) * 0x100000001B3) & MASK64
    return state


def uniform(count, seed, low, high):
    """`count` values in [low, high): xorshift32, 24 bits per value, in 32-bit operations."""
    span = sub(high, low)
    state = seed
    values = []
    for _ in range(count):
        state ^= (state << 13) & 0xFFFFFFFF
        state ^= state >> 17
        state ^= (state << 5) & 0xFFFFFFFF
        values.append(add(low, mul((state >> 8) / 16777216.0, span)))
    return values
