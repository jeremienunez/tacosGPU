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


# Rebuild the reference GGUF v3 fixture of crates/tacosgpu-core/tests/gguf.rs with
# an independent writer, read it back with an independent reader, and pin the
# figures the Rust test asserts. Layout follows gguf.h and gguf.cpp of llama.cpp
# at 868803eb50d0c014f8c68a6ab94a877e90920416. Rust is not executed here.
SCALARS = {0: "<B", 1: "<b", 2: "<H", 3: "<h", 4: "<I", 5: "<i", 6: "<f", 7: "<b",
           10: "<Q", 11: "<q", 12: "<d"}
ELEMENT_BYTES = {0: 4, 1: 2}  # F32, F16


def gguf_string(text):
    raw = text.encode("utf-8")
    return struct.pack("<Q", len(raw)) + raw


def gguf_value(kind, value):
    if kind == 8:
        return struct.pack("<i", kind) + gguf_string(value)
    return struct.pack("<i", kind) + struct.pack(SCALARS[kind], value)


def gguf_array(element, values):
    head = struct.pack("<iiQ", 9, element, len(values))
    if element == 8:
        return head + b"".join(gguf_string(v) for v in values)
    return head + b"".join(struct.pack(SCALARS[element], v) for v in values)


def pad(n, alignment):
    return -(-n // alignment) * alignment


def tensor_bytes(kind, dims):
    count = 1
    for d in dims:
        count *= d
    if kind == 41:
        assert dims[0] % 128 == 0
        return count // 128 * 18
    return count * ELEMENT_BYTES[kind]


Q1_PAYLOAD = b"".join(struct.pack("<e", d) + bytes([bits] * 16)
                      for d, bits in [(0.5, 255), (2.0, 0), (1.0, 0), (0.25, 255)])
NORM = [1.0, -2.5, 0.125]
HALVES = [0x3c00, 0xc000, 0x3800, 0x0000, 0x7bff, 0x0001]
PAIRS = [
    ("general.architecture", gguf_value(8, "tacos")),
    ("general.alignment", gguf_value(4, 32)),
    ("fixture.u8", gguf_value(0, 250)),
    ("fixture.i8", gguf_value(1, -3)),
    ("fixture.u16", gguf_value(2, 65000)),
    ("fixture.i16", gguf_value(3, -1234)),
    ("fixture.i32", gguf_value(5, -100000)),
    ("fixture.f32", gguf_value(6, 0.5)),
    ("fixture.flag", gguf_value(7, 1)),
    ("fixture.u64", gguf_value(10, 2**40 + 7)),
    ("fixture.i64", gguf_value(11, -2**40)),
    ("fixture.f64", gguf_value(12, -0.25)),
    ("fixture.shape", gguf_array(4, [256, 2])),
    ("fixture.tokens", gguf_array(8, ["a", "", "\u00e9", "\u65e5\u672c"])),
    ("fixture.mask", gguf_array(7, [1, 0, 1])),
    ("fixture.empty", gguf_array(6, [])),
]
TENSORS = [
    ("q1.weight", [256, 2], 41, Q1_PAYLOAD),
    ("norm.weight", [3], 0, struct.pack("<3f", *NORM)),
    ("half.table", [2, 3], 1, struct.pack("<6H", *HALVES)),
]


def write_gguf(alignment=32):
    out = b"GGUF" + struct.pack("<Iqq", 3, len(TENSORS), len(PAIRS))
    for key, value in PAIRS:
        if key == "general.alignment":
            value = gguf_value(4, alignment)
        out += gguf_string(key) + value
    blob = b""
    for name, dims, kind, data in TENSORS:
        assert len(data) == tensor_bytes(kind, dims)
        out += gguf_string(name) + struct.pack("<I", len(dims))
        out += struct.pack(f"<{len(dims)}q", *dims) + struct.pack("<iQ", kind, len(blob))
        blob += data + bytes(pad(len(data), alignment) - len(data))
    directory = len(out)
    return out + bytes(pad(directory, alignment) - directory) + blob, directory


def read_gguf(data):
    """Independent directory walk: returns alignment, data offset and tensor ranges."""
    pos = 4
    assert data[:4] == b"GGUF"

    def take(fmt):
        nonlocal pos
        values = struct.unpack_from(fmt, data, pos)
        pos += struct.calcsize(fmt)
        return values[0] if len(values) == 1 else values

    def text():
        nonlocal pos
        size = take("<Q")
        raw = data[pos:pos + size]
        assert len(raw) == size
        pos += size
        return raw.decode("utf-8")

    version, n_tensors, n_pairs = take("<Iqq")
    assert version == 3
    alignment = 32
    keys = []
    for _ in range(n_pairs):
        key = text()
        kind = take("<i")
        if kind == 9:
            element, count = take("<iQ")
            for _ in range(count):
                text() if element == 8 else take(SCALARS[element])
        elif kind == 8:
            text()
        else:
            value = take(SCALARS[kind])
            if key == "general.alignment":
                alignment = value
        keys.append(key)
    assert len(set(keys)) == len(keys)
    entries = []
    for _ in range(n_tensors):
        name = text()
        rank = take("<I")
        dims = [take("<q") for _ in range(rank)]
        kind, offset = take("<iQ")
        entries.append((name, dims, kind, offset))
    data_offset = pad(pos, alignment)
    expected = 0
    ranges = {}
    for name, dims, kind, offset in entries:
        size = tensor_bytes(kind, dims)
        assert offset == expected and offset % alignment == 0
        ranges[name] = (data_offset + offset, size)
        expected += pad(size, alignment)
    return alignment, pos, data_offset, ranges, keys


def fnv1a64(data):
    digest = 0xcbf29ce484222325
    for byte in data:
        digest = ((digest ^ byte) * 0x100000001b3) & (2**64 - 1)
    return digest


fixture, directory_end = write_gguf()
alignment, walked_end, data_offset, ranges, keys = read_gguf(fixture)
# 24 header bytes, 546 bytes of metadata pairs and 142 bytes of tensor entries.
assert walked_end == directory_end == 712 and (alignment, data_offset) == (32, 736)
assert len(fixture) == 896 and fnv1a64(fixture) == 0x7edb0b4e14ca72fc, hex(fnv1a64(fixture))
assert ranges == {"q1.weight": (736, 72), "norm.weight": (832, 12), "half.table": (864, 12)}
assert sum(size for _, size in ranges.values()) == 96
assert max(start + size for start, size in ranges.values()) == 876
start, size = ranges["q1.weight"]
rows = [fixture[start + r * 36:start + (r + 1) * 36] for r in range(2)]
assert [sum(sum(decode_q1_block(row[b:b + 18])) for b in (0, 18)) for row in rows] == [-192.0, -96.0]
start, size = ranges["norm.weight"]
assert list(struct.unpack("<3f", fixture[start:start + size])) == NORM
start, size = ranges["half.table"]
assert list(struct.unpack("<6e", fixture[start:start + size])) == [
    1.0, -2.0, 0.5, 0.0, 65504.0, 2.0**-24]
assert sorted(keys)[0] == "fixture.empty" and keys[0] == "general.architecture"
wide, wide_end = write_gguf(alignment=64)
wide_alignment, _, wide_offset, wide_ranges, _ = read_gguf(wide)
assert (wide_end, wide_alignment, wide_offset, len(wide)) == (712, 64, 768, 1024)
assert wide_ranges == {"q1.weight": (768, 72), "norm.weight": (896, 12), "half.table": (960, 12)}
print("GGUF Python oracle: reference fixture layout, digest, ranges and projection passed.")
