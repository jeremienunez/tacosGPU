"""Cases that the engine must reproduce, computed by the hybrid reference.

`groups` rounds chosen groups of activations to 8 bits with the rule of the records: a
null group, a lone value, subnormal values, both ends of the 32-bit range, values half
way between two steps and values beside them, then groups drawn from a fixed seed.
fixtures/hybrid/README.md describes the lines. Shares no code with the engine.
"""
import struct

from hybrid_reference import Rule

LARGEST, TINIEST, SIGN = 0x7F7FFFFF, 0x00000001, 0x80000000
SEED, DRAWN = 0x1F123BB5, 96
# The drawn values go from 1/1024 to 4096 in magnitude: the bits of the first, and the span.
LOWEST, SPAN = 0x3A800000, 0x0B000000
# The bits of the 32-bit values of each case, and the size of its groups.
HALVES = [127.0, 0.5, 1.5, 2.5, 3.5, 4.5, 125.5, 126.5, -0.5, -1.5, -2.5, -3.5, -125.5, -126.5, 63.5, -64.5]


def bits_of(value):
    return struct.unpack(">I", struct.pack(">f", value))[0]


def value_of(bits):
    return struct.unpack(">f", struct.pack(">I", bits))[0]


def drawn(seed, count):
    """Values of every size from a fixed seed: xorshift32, as scripts/operator_float32.py."""
    out = []
    for _ in range(count):
        for shift, left in ((13, True), (17, False), (5, True)):
            seed ^= (seed << shift) & 0xFFFFFFFF if left else seed >> shift
        out.append(seed & SIGN | (LOWEST + (seed >> 3) % SPAN))
    return out


def cases():
    """Name, size of a group, bits of the values."""
    beside = [bits_of(127.0)] + [bits_of(half) + step for half in (0.5, 2.5, 63.5) for step in (-1, 1)]
    return (
        ("null", 4, [0, SIGN, 0, 0]),
        ("lone", 8, [0, 0, 0, 0, 0, bits_of(0.37), 0, SIGN]),
        ("lone_tiniest", 4, [0, 0, SIGN | TINIEST, 0]),
        ("subnormal", 8, [1, 2, 3, 0x007FFFFF, SIGN | 1, SIGN | 0x00400000, 0x00000100, 0]),
        ("both_ends", 4, [LARGEST, SIGN | LARGEST, bits_of(value_of(LARGEST) / 2), SIGN | 0x00800000]),
        ("half_way", 16, [bits_of(half) for half in HALVES]),
        ("half_way_of_two", 4, [bits_of(value) for value in (254.0, 1.0, 3.0, -5.0)]),
        ("beside_half_way", 7, beside),
        ("drawn", 32, drawn(SEED, DRAWN)),
    )


def groups():
    """The lines of int8_groups.tsv."""
    out = ["# Groups of 32-bit values rounded to 8 bits by the rule of the records.",
           "# Written by scripts/hybrid_records.py: do not edit by hand.",
           "# Fields: case, size of a group, values, steps of each value, step of each group."]
    for name, size, bits in cases():
        rule, steps, scales = Rule(f"int8/{size}"), [], []
        for start in range(0, len(bits), size):
            found, scale = rule.levels([value_of(word) for word in bits[start:start + size]])
            steps += [int(step) for step in found]
            scales.append(scale)
        out.append("\t".join([name, str(size), "".join(f"{word:08x}" for word in bits),
                              ",".join(map(str, steps)), struct.pack(f">{len(scales)}d", *scales).hex()]))
    return out
