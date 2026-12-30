"""PTQ1_0 blocks and the Walsh-Hadamard rotation of the hybrid models, for the reference.

A PTQ1_0 block holds 128 weights in 28 bytes: 24 bytes of five base-3 digits, 2 bytes of
four, then a binary16 scale, low byte first. A digit is -1, 0 or +1 once 1 is taken off.
The five digits of a byte are not neighbours: the table STAGES says which weight each
holds. Definitions: ggml-quants.c of PrismML llama.cpp, commit cec1602. See docs/HYBRID.md.

Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import math
import struct

BLOCK_WEIGHTS, BLOCK_BYTES = 128, 28
SCALE_AT = 26
# A stage of the block: its first byte, its bytes, its digits per byte, its first weight.
# Digit n of byte m of a stage holds the weight first + bytes * n + m.
STAGES = ((0, 16, 5, 0), (16, 8, 5, 80), (24, 2, 4, 120))
DIGITS, BASE, BYTE = 5, 3, 256
# 3 ** 5: how many values five digits take. A byte holds ceil(value * 256 / 243).
VALUES = BASE ** DIGITS


def digits_of(byte, count):
    """The first `count` base-3 digits of a stored byte, most significant first."""
    return [((byte * BASE ** n) % BYTE * BASE) // BYTE for n in range(count)]


def byte_of(digits):
    """The stored byte of up to five digits, most significant first; missing ones are 0."""
    padded = list(digits) + [0] * (DIGITS - len(digits))
    value = 0
    for digit in padded:
        value = value * BASE + digit
    return (value * BYTE + VALUES - 1) // VALUES


def decode(block):
    """The 128 digits of a block, each -1, 0 or 1, and its scale."""
    if len(block) != BLOCK_BYTES:
        raise ValueError(f"a PTQ1_0 block has {BLOCK_BYTES} bytes, not {len(block)}")
    trits = [0] * BLOCK_WEIGHTS
    for start, count, digits, first in STAGES:
        for m in range(count):
            for n, digit in enumerate(digits_of(block[start + m], digits)):
                trits[first + count * n + m] = digit - 1
    return trits, struct.unpack_from("<e", block, SCALE_AT)[0]


def encode(trits, scale_bits):
    """The 28 bytes of a block, from 128 digits and the 16 bits of its scale."""
    out = bytearray()
    for _, count, digits, first in STAGES:
        for m in range(count):
            out.append(byte_of([trits[first + count * n + m] + 1 for n in range(digits)]))
    return bytes(out) + struct.pack("<H", scale_bits)


def rows(payload, count, width):
    """The rows of a table as it is stored: `count` rows of `width` weights, each weight a
    digit times the scale of its block."""
    if width % BLOCK_WEIGHTS:
        raise ValueError(f"a row of {width} weights is not whole blocks of {BLOCK_WEIGHTS}")
    row_bytes = width // BLOCK_WEIGHTS * BLOCK_BYTES
    if len(payload) != count * row_bytes:
        raise ValueError(f"{len(payload)} bytes for {count} rows of {width} weights")
    table = []
    for start in range(0, len(payload), row_bytes):
        row = []
        for at in range(start, start + row_bytes, BLOCK_BYTES):
            trits, scale = decode(payload[at:at + BLOCK_BYTES])
            row += [trit * scale for trit in trits]
        table.append(row)
    return table


def entry(row, column, block):
    """One entry of the normalized Sylvester matrix: the definition, written out."""
    sign = -1.0 if bin(row & column).count("1") % 2 else 1.0
    return sign / math.sqrt(block)


def rotate_by_definition(values, block):
    """Each group of `block` values multiplied by the matrix, entry by entry."""
    out = []
    for start in range(0, len(values), block):
        group = values[start:start + block]
        out += [math.fsum(entry(r, c, block) * group[c] for c in range(block))
                for r in range(block)]
    return out


def rotate(values, block):
    """The same product by sums and differences: used on the rows of the tables, and held
    against the definition by the tests."""
    if block < 1 or block & (block - 1) or len(values) % block:
        raise ValueError(f"{len(values)} values are not whole groups of {block}, a power of two")
    out = list(values)
    for start in range(0, len(out), block):
        step = 1
        while step < block:
            for low in range(start, start + block, 2 * step):
                for i in range(low, low + step):
                    a, b = out[i], out[i + step]
                    out[i], out[i + step] = a + b, a - b
            step *= 2
    scale = 1.0 / math.sqrt(block)
    return [value * scale for value in out]
