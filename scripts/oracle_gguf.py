#!/usr/bin/env python3
"""Independent reader of the reference GGUF v3 file, and the figures it must give."""
import struct

from oracle_gguf_fixture import NORM, SCALARS, pad, tensor_bytes, write_gguf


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


def check(decode_q1_block):
    """Write the fixture, read it back and pin the figures the Rust test asserts."""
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
