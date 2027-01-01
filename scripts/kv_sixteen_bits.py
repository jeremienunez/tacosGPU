"""The 16-bit numbers of the KV cache, written a second time without any Rust code.

Python packs a binary16 itself, to the nearest, ties to even. The cache adds two rules, for
the two cases that a graphics card may read its own way: a number too small for a normal
binary16 is a zero, without a sign, and one too large is the largest finite number.
"""
import math
import struct

from operator_float32 import bits, fingerprint, from_bits

SMALLEST_NORMAL = 0x0400
LARGEST = 65504.0
SMALLEST = 2.0 ** -14
# Under the smallest normal number, binary16 counts in steps of 2^-24.
HALF_STEP = 2.0 ** -25
SWEEP_STEP = 4093
SWEEPS = ((0x00000000, 0x7F7FFFFF), (0x80000000, 0xFF7FFFFF))


def rounded(value):
    """The 16 bits that store a finite 32-bit value."""
    held = math.copysign(min(abs(value), LARGEST), value)
    half = struct.unpack("<H", struct.pack("<e", held))[0]
    return half if half & 0x7FFF >= SMALLEST_NORMAL else 0


def opened(half):
    return struct.unpack("<e", struct.pack("<H", half))[0]


def around(value):
    """A value and its two neighbours among the 32-bit floats."""
    return [from_bits(bits(value) + step) for step in (-1, 0, 1)]


def cases():
    """Both signs of the values where the rule changes its answer."""
    between = [1 + step * 2.0 ** -11 for step in (1, 2, 3)]  # midway, a 16-bit number, midway
    edges = [SMALLEST - HALF_STEP, SMALLEST, 2 - 2.0 ** -11, 65503.0, LARGEST, 65520.0, 65536.0]
    found = [0.0, from_bits(1), 1e-10, 0.1, math.pi, from_bits(0x7F7FFFFF)]
    found += [near for value in between + edges for near in around(value)]
    return [signed for value in found for signed in (value, -value)]


def lines():
    for value in cases():
        half = rounded(value)
        yield f"value\t{bits(value):08x}\t{half:04x}\t{bits(opened(half)):08x}"
    for first, last in SWEEPS:
        words = range(first, last + 1, SWEEP_STEP)
        read = [opened(rounded(from_bits(word))) for word in words]
        yield (f"sweep\t{first:08x}\t{last:08x}\t{SWEEP_STEP}\t{len(words)}"
               f"\tfnv:{fingerprint(read):016x}")
