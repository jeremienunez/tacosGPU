"""Where each tensor of a GGUF file is, and its tables written out on the graphics card.

Two kinds of tables: Q1_0, one sign for each weight, and PTQ1_0, one of three values for
each weight, both with one binary16 scale for 128 weights. The packed bytes of the file
stay on the card; a table is written out in 32 bits only while a product reads it.
"""
import struct

import cupy as cp
import numpy as np

SCALARS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
TEXT, LIST, ALIGNMENT, BLOCK = 8, 9, 32, 128
F32, Q1, PTQ1 = 0, 41, 143
BYTES = {Q1: 18, PTQ1: 28}
# The three stages of a PTQ1_0 block: first byte, bytes, digits in a byte, first weight.
STAGES = ((0, 16, 5, 0), (16, 8, 5, 80), (24, 2, 4, 120))


def places():
    """For each weight of a PTQ1_0 block, its byte and the power of three that lifts its digit."""
    byte, power = np.zeros(BLOCK, "i8"), np.zeros(BLOCK, "u2")
    for start, count, digits, first in STAGES:
        for n in range(digits):
            for m in range(count):
                byte[first + count * n + m], power[first + count * n + m] = start + m, 3 ** n
    return cp.asarray(byte), cp.asarray(power)


def directory(data):
    """The keys of the file, and for each tensor its kind, its sizes (input first), its start."""
    at = 4

    def take(code):
        nonlocal at
        size = struct.calcsize("<" + code)
        at += size
        return struct.unpack("<" + code, data[at - size:at].tobytes())[0]

    def text():
        nonlocal at
        size = take("Q")
        at += size
        return data[at - size:at].tobytes().decode("utf-8")

    def value(kind):
        if kind == TEXT:
            return text()
        if kind == LIST:
            inner, count = take("I"), take("Q")
            return [value(inner) for _ in range(count)]
        return take(SCALARS[kind])

    if data[:4].tobytes() != b"GGUF" or take("I") != 3:
        raise ValueError("not a GGUF v3 file")
    tensors, pairs = take("Q"), take("Q")
    keys = {}
    for _ in range(pairs):
        name = text()
        keys[name] = value(take("I"))
    entries = [(text(), [take("Q") for _ in range(take("I"))], take("I"), take("Q")) for _ in range(tensors)]
    start = -(-at // ALIGNMENT) * ALIGNMENT
    return keys, {name: (kind, sizes, start + offset) for name, sizes, kind, offset in entries}


class Weights:
    def __init__(self, path):
        data = np.memmap(path, mode="r", dtype="u1")
        self.keys, self.tensors = directory(data)
        self.byte, self.power = places()
        self.packed = {}
        for name, (kind, sizes, start) in self.tensors.items():
            count = int(np.prod(sizes))
            size = count * 4 if kind == F32 else count // BLOCK * BYTES[kind]
            self.packed[name] = cp.asarray(np.array(data[start:start + size]))

    def ternary(self, name):
        return self.tensors[name][0] == PTQ1

    def gains(self, name):
        """A tensor of 32-bit values: one row for each output when it has two sizes."""
        sizes = self.tensors[name][1]
        return self.packed[name].view("f4").reshape(sizes[::-1])

    def table(self, name, rows=None):
        """A packed table as the file holds it, one row for each output, in 32 bits."""
        kind, sizes, _ = self.tensors[name]
        if kind == F32:
            return self.gains(name)
        blocks = self.packed[name].reshape(sizes[1], sizes[0] // BLOCK, BYTES[kind])
        if rows is not None:
            blocks = blocks[rows]
        if kind == Q1:
            scale = cp.ascontiguousarray(blocks[..., :2]).view("f2").astype("f4")
            bits = blocks[..., 2:, None] >> cp.arange(8, dtype="u1") & 1
            steps = bits.reshape(*blocks.shape[:-1], BLOCK).astype("f4") * 2 - 1
        else:
            scale = cp.ascontiguousarray(blocks[..., 26:]).view("f2").astype("f4")
            lifted = blocks[..., self.byte].astype("u2") * self.power & 255
            steps = (lifted * 3 >> 8).astype("f4") - 1
        return (steps * scale).reshape(*blocks.shape[:-2], sizes[0])
