#!/usr/bin/env python3
"""Independent mathematical cross-check of the algorithm; NOT a Rust test run."""
import random

def dot_ref(w, a):
    return sum(x * y for x, y in zip(w, a))

def dot_planes(w, a, binary):
    planes = [
        sum(((x & 255) >> p & 1) << i for i, x in enumerate(a))
        for p in range(8)
    ]
    positive = sum((x == 1) << i for i, x in enumerate(w))
    negative = 0 if binary else sum((x == -1) << i for i, x in enumerate(w))
    result = sum(
        (bin(plane & positive).count("1") - bin(plane & negative).count("1"))
        * (-128 if p == 7 else 1 << p)
        for p, plane in enumerate(planes)
    )
    return 2 * result - sum(a) if binary else result

count = 0
for binary in (True, False):
    for w in (-1, 0, 1):
        if binary and w == 0:
            continue
        for a in range(-128, 128):
            assert dot_planes([w], [a], binary) == w * a
            count += 1
rng = random.Random(0x7d13_af36)
for binary in (True, False):
    for n in range(1, 33):
        for _ in range(100):
            w = rng.choices([-1, 1] if binary else [-1, 0, 1], k=n)
            a = [rng.randrange(-128, 128) for _ in range(n)]
            assert dot_ref(w, a) == dot_planes(w, a, binary)
            count += 1
assert dot_ref([1, -1, 1, -1, 1], [-128, 127, -1, 0, 1]) == -255
assert dot_ref([1, 0, -1, 1, 0], [-128, 127, -1, 0, 1]) == -127
assert .5 * dot_ref([1,-1,1,-1,1], [1,2,-3,4,.5]) == -3.75
assert 2 * dot_ref([-1,1,-1,1,-1], [1,2,-3,4,.5]) == 15
assert .25 * dot_ref([1,0,-1,1,0], [2,3,4,-2,7]) == -1
print(f"Independent Python oracle: {count} signed/block cases + 5 golden expectations passed.")

# Compare the Q1_0 scale conversion formula to Python's binary16 codec.
# This oracle checks the formula independently of whether Rust can execute here.
import math
import struct


def f32_bits(value):
    return struct.unpack("<I", struct.pack("<f", value))[0]


def q1_scale_bits(half):
    sign = (half & 0x8000) << 16
    exponent = (half >> 10) & 31
    fraction = half & 0x03ff
    if exponent == 31:
        return None
    if exponent == 0:
        return sign | f32_bits(fraction / 2**24)
    return sign | ((exponent + 112) << 23) | (fraction << 13)


for half in range(1 << 16):
    reference, = struct.unpack("<e", struct.pack("<H", half))
    expected = f32_bits(reference) if math.isfinite(reference) else None
    assert q1_scale_bits(half) == expected, hex(half)


def decode_q1_block(payload):
    scale, mask = struct.unpack("<e16s", payload)
    return [scale if mask[i // 8] & (1 << (i % 8)) else -scale for i in range(128)]


single = decode_q1_block(bytes([0, 0x38, 0x81, 1] + [0] * 13 + [128]))
assert [i for i, value in enumerate(single) if value > 0] == [0, 7, 8, 127]
assert sum(single) == -60.0
sums = [sum(decode_q1_block(struct.pack("<e", d) + bytes([bits] * 16)))
        for d, bits in [(0.5, 255), (2.0, 0), (1.0, 0), (0.25, 255)]]
assert [sum(sums[:2]), sum(sums[2:])] == [-192.0, -96.0]
print("Q1_0 Python oracle: 65,536 FP16 encodings and two projection fixtures passed.")


# The GGUF oracle has its own files: oracle_gguf_fixture.py writes the reference
# file, oracle_gguf.py reads it back and pins the figures. It reuses the block
# decoder above.
import oracle_gguf

oracle_gguf.check(decode_q1_block)
