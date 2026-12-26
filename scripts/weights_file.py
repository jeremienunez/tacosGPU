"""The file of a small model, written from its record of configuration and from seeds.

The record gives the keys and the sorts of tensors of the model. Each tensor gets a
payload drawn from a seed of its own, so that no two tensors hold the same bytes. The
file is a GGUF v3 file as llama.cpp lays it out: header, pairs, tensor entries, then each
payload at a multiple of 32 bytes. Nothing here imports the Rust code or reads its
output: the tests build the same file from the same record and the same seeds.
"""
import struct
import sys

from operator_float32 import bits, from_bits, uniform
from oracle_gguf_fixture import gguf_string, pad, tensor_bytes
from position_oracle import drawn_bytes

ALIGNMENT = 32
STORAGE = {"Q1_0": 41, "F32": 0}
BLOCKS_KEY = "qwen3.block_count"
IN_A_BLOCK = "blk.N."
# One seed per tensor, in the order of the file: a step that never gives zero.
SEED_STEP = 0x9E3779B9
# Gains are drawn between -2 and 2: a gain may be negative.
GAIN_LOW, GAIN_HIGH = -2.0, 2.0
# A value of a pair: its type, then its bytes. A list of texts holds empty texts.
STORED = {
    "UINT32": lambda value: struct.pack("<iI", 4, int(value)),
    "FLOAT32": lambda value: struct.pack("<iI", 6, int(value, 16)),
    "STRING": lambda value: struct.pack("<i", 8) + gguf_string(value),
    "STRINGS": lambda value: struct.pack("<iiQ", 9, 8, int(value)) + gguf_string("") * int(value),
}


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"model_weights.py: {message}")


def described(record):
    """The pairs of a record of configuration, and its tensors in the order of the file:
    those outside the blocks, then those of each block in turn. A tensor is its name, its
    storage and its sizes. The lines are those that model_configuration.py computes: it
    has checked every key and every sort before it gives one."""
    fields = [line.split("\t") for line in record]
    pairs = [tuple(field[1:]) for field in fields if field[0] == "key"]
    blocks = int({key: value for key, _, value in pairs}[BLOCKS_KEY])
    sorts = [(field[1], field[2], [int(size) for size in field[3].split("x")])
             for field in fields if field[0] == "tensor"]
    tensors = [sort for sort in sorts if not sort[0].startswith(IN_A_BLOCK)]
    for block in range(blocks):
        tensors += [(f"blk.{block}.{name[len(IN_A_BLOCK):]}", storage, sizes)
                    for name, storage, sizes in sorts if name.startswith(IN_A_BLOCK)]
    return pairs, tensors


def source(place, storage, sizes):
    """How the payload of the tensor at this place of the file is drawn."""
    seed = SEED_STEP * (place + 1) & 0xFFFFFFFF
    if storage == "Q1_0":
        return f"bytes:{tensor_bytes(STORAGE[storage], sizes)}:{seed:08x}"
    return f"draw:{sizes[0]}:{seed:08x}:{bits(GAIN_LOW):08x}:{bits(GAIN_HIGH):08x}"


def drawn(field):
    """The values that a `draw:` field names: how many, a seed and two bounds."""
    count, seed, low, high = field[len("draw:"):].split(":")
    return uniform(int(count), int(seed, 16), from_bits(int(low, 16)), from_bits(int(high, 16)))


def payload(field):
    """The bytes that a source names: drawn bytes, or drawn values low byte first."""
    if field.startswith("bytes:"):
        count, seed = field[len("bytes:"):].split(":")
        return drawn_bytes(int(count), int(seed, 16))
    values = drawn(field)
    return struct.pack(f"<{len(values)}f", *values)


def build(pairs, tensors, sources):
    """Every byte of the file: the directory, then each payload padded to the alignment."""
    out = b"GGUF" + struct.pack("<IQQ", 3, len(tensors), len(pairs))
    for key, kind, value in pairs:
        out += gguf_string(key) + STORED[kind](value)
    blob = b""
    for (name, storage, sizes), field in zip(tensors, sources):
        data = payload(field)
        require(len(data) == tensor_bytes(STORAGE[storage], sizes),
                f"{name}: {len(data)} bytes drawn for a tensor of {field.split(':')[0]} {sizes}")
        out += gguf_string(name) + struct.pack(f"<I{len(sizes)}Q", len(sizes), *sizes)
        out += struct.pack("<IQ", STORAGE[storage], len(blob))
        blob += data + bytes(pad(len(data), ALIGNMENT) - len(data))
    return out + bytes(pad(len(out), ALIGNMENT) - len(out)) + blob
