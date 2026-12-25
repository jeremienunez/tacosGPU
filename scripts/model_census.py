"""The tensors that a dense Qwen3 file must hold, and the census of a manifest.

The table is written from the pinned source of the reference runtime
(src/models/qwen3.cpp, `load_arch_tensors`), with no Rust code. model_configuration.py
runs the census after it has read the keys, then compares the header line with what the
other lines hold. See docs/CONFIGURATION.md.
"""
import re
import sys
from math import prod


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"model_configuration.py: {message}")


def tensor_kinds(read):
    """The tensors that the reference runtime creates for this architecture: outside the
    blocks, then in each block. A matrix is a 1-bit table; gains are 32-bit floats."""
    wide, hidden, head = read["embedding"], read["feed_forward"], read["head"]
    queries, keys = read["heads"] * head, read["kv_heads"] * head
    outside = [("token_embd.weight", "Q1_0", [wide, read["vocabulary"]]),
               ("output_norm.weight", "F32", [wide])]
    block = [("attn_norm.weight", "F32", [wide]),
             ("attn_q.weight", "Q1_0", [wide, queries]),
             ("attn_k.weight", "Q1_0", [wide, keys]),
             ("attn_v.weight", "Q1_0", [wide, keys]),
             ("attn_q_norm.weight", "F32", [head]),
             ("attn_k_norm.weight", "F32", [head]),
             ("attn_output.weight", "Q1_0", [queries, wide]),
             ("ffn_norm.weight", "F32", [wide]),
             ("ffn_gate.weight", "Q1_0", [wide, hidden]),
             ("ffn_up.weight", "Q1_0", [wide, hidden]),
             ("ffn_down.weight", "Q1_0", [hidden, wide])]
    return outside, block


def census(read, tensors):
    """Every tensor of the table is there as the table says, and no other tensor is."""
    outside, block = tensor_kinds(read)

    def expect(name, kind, dims):
        require(name in tensors, f"{name}: absent")
        found = tensors[name]
        require(found["kind"] == kind, f"{name}: stored as {found['kind']}, read as {kind}")
        require(found["dims"] == dims, f"{name}: {found['dims']}, the keys say {dims}")
        elements = prod(dims)
        require(elements < (1 << 63), f"{name}: element count exceeds int64")
        if kind == "Q1_0":
            require(dims[0] % 128 == 0, f"{name}: invalid Q1_0 row")
            blocks = elements // 128
            require(found.get("blocks") == str(blocks), f"{name}: invalid blocks")
            size = blocks * 18
        else:
            size = elements * 4
        require(found["bytes"] == size, f"{name}: invalid byte count")
    for name, kind, dims in outside:
        expect(name, kind, dims)
    # An absent tensor stops the walk: it never takes more steps than the manifest has lines.
    for index in range(read["blocks"]):
        for name, kind, dims in block:
            expect(f"blk.{index}.{name}", kind, dims)
    names = {name for name, _, _ in block}
    for name in tensors:
        # The reference runtime writes a block number without leading zeros.
        inside = re.fullmatch(r"blk\.(0|[1-9][0-9]{0,9})\.(.+)", name)
        known = inside and inside[2] in names and int(inside[1]) < read["blocks"]
        require(known or name in {name for name, _, _ in outside}, f"{name}: a tensor that is not read")
    return outside, block


def header_counts(lines, pairs, tensors):
    """The header line, once, states the version that the reader of the engine accepts and
    counts what the other lines hold: the pairs, the tensors and the bytes of the tensors."""
    headers = [line.split("\t")[1:] for line in lines if line.split("\t")[0] == "header"]
    require(len(headers) == 1, f"header: {len(headers)} lines")
    stated = dict(field.partition("=")[::2] for field in headers[0])
    require(len(stated) == len(headers[0]), "header: a field given twice")
    held = {"version": 3, "pairs": len(pairs), "tensors": len(tensors),
            "tensor_bytes": sum(tensor["bytes"] for tensor in tensors.values())}
    for name, count in held.items():
        require(stated.get(name) == str(count), f"header: {name} is not {count}")
