#!/usr/bin/env python3
"""Write, or check, the memory figures of the pinned model.

The figures are the bytes that the model file fixes: weights, scales, stored
tokenizer, one row of logits, and the KV cache at a few contexts. They are
computed here from the reference manifest of the pinned file, which the
reader of another project wrote. No Rust code and no model file are used.
The Rust test M08 computes the same lines from the real file. See
docs/MEMORY.md.

    model_memory.py --write <file.tsv>
    model_memory.py --check <file.tsv>

Needs Python 3.9 and nothing else.
"""
import argparse
import re
import sys
import zlib
from pathlib import Path

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures" / "bonsai-1.7b"
HEADER = [
    "# Bytes that the pinned Bonsai 1.7B Q1_0 file fixes. Arithmetic, not a measure.",
    "# Written by scripts/model_memory.py from reference_directory.tsv: do not edit by hand.",
    "# Lines and fields are described in fixtures/bonsai-1.7b/README.md.",
]
ARCHITECTURE = b"qwen3"
SHAPE_KEYS = {
    "blocks": "qwen3.block_count",
    "embedding": "qwen3.embedding_length",
    "kv_heads": "qwen3.attention.head_count_kv",
    "key_length": "qwen3.attention.key_length",
    "value_length": "qwen3.attention.value_length",
    "trained_context": "qwen3.context_length",
}
TOKENS = "tokenizer.ggml.tokens"
NUMBER_BYTES = {"UINT8": 1, "INT8": 1, "BOOL": 1, "UINT16": 2, "INT16": 2, "UINT32": 4,
                "INT32": 4, "FLOAT32": 4, "UINT64": 8, "INT64": 8, "FLOAT64": 8}
Q1_BYTES, Q1_SCALE_BYTES, LOGIT_BYTES = 18, 2, 4
KV_STORAGE = {"F32": 4, "F16": 2}
# US-07 of the PO names 512 and 2048; the trained context is added to them.
CONTEXTS = (512, 2048)
# The manifest is 34 kB and the figures under 1 kB: a longer file is not one of them.
LONGEST_FILE = 1 << 20


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"model_memory.py: {message}")


def read_lines(path):
    """The lines of a small text file; a file over the limit is not read in full."""
    with path.open("rb") as stream:
        content = stream.read(LONGEST_FILE + 1)
    require(len(content) <= LONGEST_FILE, f"{path}: longer than {LONGEST_FILE} bytes")
    return content.decode("utf-8").splitlines()


def read_manifest(path, *, lines=None):
    """The pairs, the tensors and the header fields of a reference manifest."""
    pairs, tensors, header = {}, {}, {}
    for line in read_lines(path) if lines is None else lines:
        fields = line.split("\t")
        if fields[0] == "meta":
            require(len(fields) == 4 and fields[1] not in pairs, f"unreadable line: {line}")
            pairs[fields[1]] = (fields[2], fields[3])
        elif fields[0] == "tensor":
            require(len(fields) >= 6 and fields[1] not in tensors, f"unreadable line: {line}")
            extra = dict(field.split("=", 1) for field in fields[6:])
            require(
                extra.keys().isdisjoint({"kind", "bytes", "dims"}),
                f"{fields[1]}: duplicate tensor field"
            )
            require(len(extra) == len(fields) - 6, f"{fields[1]}: a field given twice")
            tensors[fields[1]] = {"kind": fields[2], "bytes": int(fields[5]), **extra,
                                  "dims": [int(dim) for dim in fields[3].split("x")]}
        elif fields[0] == "header":
            header = dict(field.split("=", 1) for field in fields[1:])
    require(pairs and tensors and "tensor_bytes" in header, f"{path}: not a reference manifest")
    return pairs, tensors, header


def length(key, raw):
    """GGUF string sizes and array lengths are unsigned 64-bit counts."""
    require(re.fullmatch(r"[0-9]{1,20}", raw), f"{key}: invalid length {raw}")
    value = int(raw)
    require(value < (1 << 64), f"{key}: length out of range")
    return value


def model_shape(pairs, tensors):
    """The figures the keys declare, checked against the tensors."""
    kind, stored = pairs.get("general.architecture", ("", ""))
    wanted = f"{len(ARCHITECTURE)}:{zlib.crc32(ARCHITECTURE):08x}"
    require(kind == "STRING" and stored == wanted, "the architecture is not qwen3")
    shape = {}
    for name, key in SHAPE_KEYS.items():
        require(key in pairs, f"{key}: absent")
        kind, stored = pairs[key]
        require(kind == "UINT32" and int(stored) > 0, f"{key}: not a positive UINT32")
        shape[name] = int(stored)
    require(TOKENS in pairs, f"{TOKENS}: absent")
    kind, stored = pairs[TOKENS]
    require(kind == "ARRAY" and stored.startswith("STRING:"), f"{TOKENS}: not a list of texts")
    shape["vocabulary"] = length(TOKENS, stored.split(":")[1])
    require(shape["vocabulary"] > 0, f"{TOKENS}: empty")

    def expect(name, rows):
        dims = tensors.get(name, {}).get("dims")
        require(dims == [shape["embedding"], rows], f"{name}: {dims}, the keys say "
                f"{shape['embedding']}x{rows}")
    expect("token_embd.weight", shape["vocabulary"])
    for block in range(shape["blocks"]):
        expect(f"blk.{block}.attn_k.weight", shape["kv_heads"] * shape["key_length"])
        expect(f"blk.{block}.attn_v.weight", shape["kv_heads"] * shape["value_length"])
    for name in tensors:
        projection = re.fullmatch(r"blk\.([0-9]+)\.attn_[kv]\.weight", name)
        if projection:
            # A UINT32 block count has at most ten decimal digits.
            index = projection[1].lstrip("0") or "0"
            require(len(index) <= 10 and int(index) < shape["blocks"],
                    f"{name}: a block beyond the declared count")
    return shape


def stored_bytes(key, kind, stored):
    """Bytes of one metadata value: a number, a text, or the elements of a list."""
    if kind == "STRING":
        return length(key, stored.partition(":")[0])
    if kind == "ARRAY":
        fields = stored.split(":", 3)
        require(len(fields) == 4, f"{key}: invalid array")
        length(key, fields[1])
        return length(key, fields[2])
    require(kind in NUMBER_BYTES, f"unknown value type {kind}")
    return NUMBER_BYTES[kind]


def file_items(pairs, tensors, header, shape):
    """Weights, scales, tokenizer and logits, in bytes."""
    total = sum(tensor["bytes"] for tensor in tensors.values())
    require(total == int(header["tensor_bytes"]), "the tensors do not add up to the header")
    scales = 0
    for name, tensor in tensors.items():
        if tensor["kind"] == "Q1_0":
            # The reference reader counted the blocks itself: both counts must agree.
            require(int(tensor["blocks"]) * Q1_BYTES == tensor["bytes"], f"{name}: not whole blocks")
            scales += int(tensor["blocks"]) * Q1_SCALE_BYTES
    tokenizer = sum(stored_bytes(key, *value) for key, value in pairs.items()
                    if key.startswith("tokenizer."))
    return {"weights": total - scales, "scales": scales, "tokenizer": tokenizer,
            "logits": shape["vocabulary"] * LOGIT_BYTES}


def kv_cache_bytes(shape, context, bytes_per_value):
    """For every block and every cell, one key and one value per KV head."""
    require(0 < context <= shape["trained_context"], f"context {context} is out of range")
    per_cell = shape["kv_heads"] * (shape["key_length"] + shape["value_length"])
    return shape["blocks"] * context * per_cell * bytes_per_value


def lines(manifest):
    pairs, tensors, header = read_manifest(manifest)
    shape = model_shape(pairs, tensors)
    order = ("blocks", "embedding", "kv_heads", "key_length", "value_length", "vocabulary",
             "trained_context")
    out = ["\t".join(["shape"] + [f"{name}={shape[name]}" for name in order])]
    items = file_items(pairs, tensors, header, shape)
    out += [f"item\t{name}\t{count}" for name, count in items.items()]
    for storage, size in KV_STORAGE.items():
        for context in sorted({*CONTEXTS, shape["trained_context"]}):
            out.append(f"kv\t{storage}\t{context}\t{kv_cache_bytes(shape, context, size)}")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    parser.add_argument("--manifest", type=Path, default=FIXTURES / "reference_directory.tsv")
    arguments = parser.parse_args()
    fresh = lines(arguments.manifest)
    if arguments.write:
        arguments.write.write_text("\n".join(HEADER + fresh) + "\n", encoding="utf-8")
        print(f"Memory figures written: {len(fresh)} lines.")
    if arguments.check:
        recorded = [line for line in read_lines(arguments.check) if not line.startswith("#")]
        for wanted, found in zip(recorded, fresh):
            require(wanted == found, f"recorded `{wanted}`, computed `{found}`")
        require(len(recorded) == len(fresh), f"{len(recorded)} recorded lines, {len(fresh)} computed")
        print(f"Memory figures reproduced: {len(fresh)} lines identical.")


if __name__ == "__main__":
    main()
