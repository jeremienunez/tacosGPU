#!/usr/bin/env python3
"""Independent writer of the reference GGUF v3 file used by the oracle."""
import struct

# Rebuilds the reference GGUF v3 fixture of crates/tacosgpu-core/tests/gguf.rs.
# Layout follows gguf.h and gguf.cpp of llama.cpp at
# 868803eb50d0c014f8c68a6ab94a877e90920416. Rust is not executed here.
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
