#!/usr/bin/env python3
"""Write the file of a small hybrid model from fixtures/hybrid/models.tsv.

    hybrid_small.py <model> <file.gguf>

The file is a GGUF v3 file laid out as the pinned Ternary-Bonsai files: the keys of
`qwen35` and of `prism.hadamard`, PTQ1_0 tables stored rotated, 32-bit gains. No file is
kept in the repository: each tensor is drawn from a seed of its own, so that the tests
of the engine build the same bytes from the same lines. The recipe is described in
fixtures/hybrid/README.md. Nothing here imports the Rust code or reads its output.
Needs Python 3.9 and nothing else.
"""
import struct
import sys
from pathlib import Path

from hybrid_ptq import BLOCK_WEIGHTS, encode
from operator_float32 import uniform

MODELS = Path(__file__).resolve().parents[1] / "fixtures" / "hybrid" / "models.tsv"
ALIGNMENT, VERSION = 32, 3
PTQ, F32 = 143, 0
U32, I32, FLOAT, BOOL, STRING, ARRAY = 4, 5, 6, 7, 8, 9
# One seed per tensor, in the order of the file, and one for the signs: never zero.
SEED_STEP, SIGN_STEP, WORD = 0x9E3779B9, 0x85EBCA6B, 0xFFFFFFFF
# A scale is a binary16 between 1/16 and 1/8: these high bits, then ten drawn bits.
SCALE_BASE, SCALE_DRAWN = 0x2C00, 0x03FF
# The bounds of the 32-bit values of a tensor, by the end of its name.
BOUNDS = (("ssm_a", -1.5, -0.0625), ("ssm_dt.bias", -1.0, 1.0), ("ssm_conv1d.weight", -0.5, 0.5),
          ("ssm_alpha.weight", -0.125, 0.125), ("ssm_beta.weight", -0.125, 0.125),
          ("norm.weight", 0.5, 1.5))
ROTATED = "token_embd.weight"
Q, H, T = "qwen35.", "prism.hadamard.", "tokenizer.ggml."


def settings(path=MODELS):
    """The lines of each model: a setting is a whole number unless it cannot be one."""
    models = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            model, name, value = line.split("\t")
            models.setdefault(model, {})[name] = int(value) if value.isdigit() else value
    return models


def words(seed):
    """Drawn 24-bit numbers: the xorshift32 of operator_float32.uniform."""
    state = seed
    while True:
        state ^= (state << 13) & WORD
        state ^= state >> 17
        state ^= (state << 5) & WORD
        yield state >> 8


def recurrent(s, block):
    """Whether a block is recurrent: every block but the last of each interval."""
    return (block + 1) % s["interval"] != 0


def layout(s):
    """The tensors in the order of the file: name, storage, sizes with the input first."""
    n, ff, d, size = s["width"], s["feed_forward"], s["head_length"], s["state"]
    values = s["value_heads"]
    inner = size * values
    mixed = 2 * size * s["key_heads"] + inner
    shared = {"attn_norm.weight": (F32, [n]), "post_attention_norm.weight": (F32, [n]),
              "ffn_gate.weight": (PTQ, [n, ff]), "ffn_up.weight": (PTQ, [n, ff]),
              "ffn_down.weight": (PTQ, [ff, n])}
    memory = {"attn_qkv.weight": (PTQ, [n, mixed]), "attn_gate.weight": (PTQ, [n, inner]),
              "ssm_out.weight": (PTQ, [inner, n]),
              "ssm_conv1d.weight": (F32, [s["kernel"], mixed]),
              "ssm_alpha.weight": (F32, [n, values]), "ssm_beta.weight": (F32, [n, values]),
              "ssm_a": (F32, [values]), "ssm_dt.bias": (F32, [values]),
              "ssm_norm.weight": (F32, [size])}
    attention = {"attn_q.weight": (PTQ, [n, 2 * d * s["heads"]]),
                 "attn_k.weight": (PTQ, [n, d * s["kv_heads"]]),
                 "attn_v.weight": (PTQ, [n, d * s["kv_heads"]]),
                 "attn_output.weight": (PTQ, [d * s["heads"], n]),
                 "attn_q_norm.weight": (F32, [d]), "attn_k_norm.weight": (F32, [d])}
    separate = s["rotation_version"] == 1
    tensors = [("output.weight", PTQ, [n, s["vocabulary"]])] if separate else []
    tensors += [("output_norm.weight", F32, [n]), (ROTATED, PTQ, [n, s["vocabulary"]])]
    for block in range(s["blocks"]):
        own = {**shared, **(memory if recurrent(s, block) else attention)}
        tensors += [(f"blk.{block}.{name}", *own[name]) for name in sorted(own)]
    return tensors


def payload(name, storage, sizes, seed):
    """The bytes of a tensor: drawn digits and scales, or drawn 32-bit values."""
    count = 1
    for size in sizes:
        count *= size
    if storage == F32:
        low, high = next((low, high) for end, low, high in BOUNDS if name.endswith(end))
        return struct.pack(f"<{count}f", *uniform(count, seed, low, high))
    draw, out = words(seed), bytearray()
    for _ in range(count // BLOCK_WEIGHTS):
        trits = [next(draw) % 3 - 1 for _ in range(BLOCK_WEIGHTS)]
        out += encode(trits, SCALE_BASE | next(draw) & SCALE_DRAWN)
    return bytes(out)


def text(value):
    data = value.encode("utf-8")
    return struct.pack("<Q", len(data)) + data


def stored(kind, value):
    """A value of a pair: its type, then its bytes."""
    if kind == STRING:
        return struct.pack("<I", STRING) + text(value)
    if kind == ARRAY:
        inner, items = value
        packed = b"".join(text(item) if inner == STRING else struct.pack("<i", item)
                          for item in items)
        return struct.pack("<IIQ", ARRAY, inner, len(items)) + packed
    if kind == BOOL:
        return struct.pack("<I?", BOOL, value)
    return struct.pack("<II", kind, int(value, 16) if kind == FLOAT else value)


def signs_of(s, tensors):
    """The widths that a rotated table has for input, in rising order, and their signs."""
    widths = sorted({sizes[0] for _, storage, sizes in tensors if storage == PTQ})
    draw = words((int(s["seed"], 16) ^ SIGN_STEP) & WORD)
    return widths, [1 if next(draw) & 1 else -1 for _ in range(sum(widths))]


def pairs(s, name, tensors):
    """The keys of the file, in its order."""
    widths, signs = signs_of(s, tensors)
    rotated = [tensor for tensor, storage, _ in tensors if storage == PTQ and tensor != ROTATED]
    sections = [int(value) for value in s["sections"].split(",")]
    tokens = [str(token) for token in range(s["vocabulary"])]
    end = s["end_of_text"]
    found = [
        ("general.architecture", STRING, "qwen35"),
        ("general.name", STRING, f"hybrid-small-{name}"),
        (Q + "block_count", U32, s["blocks"]), (Q + "context_length", U32, s["context"]),
        (Q + "embedding_length", U32, s["width"]), (Q + "feed_forward_length", U32, s["feed_forward"]),
        (Q + "attention.head_count", U32, s["heads"]),
        (Q + "attention.head_count_kv", U32, s["kv_heads"]),
        (Q + "rope.dimension_sections", ARRAY, (I32, sections)),
        (Q + "rope.freq_base", FLOAT, s["frequency_base"]),
        (Q + "attention.layer_norm_rms_epsilon", FLOAT, s["epsilon"]),
        (Q + "attention.key_length", U32, s["head_length"]),
        (Q + "attention.value_length", U32, s["head_length"]),
        (Q + "ssm.conv_kernel", U32, s["kernel"]),
        (Q + "ssm.state_size", U32, s["state"]),
        (Q + "ssm.group_count", U32, s["key_heads"]),
        (Q + "ssm.time_step_rank", U32, s["value_heads"]),
        (Q + "ssm.inner_size", U32, s["state"] * s["value_heads"]),
        (Q + "full_attention_interval", U32, s["interval"]),
        (Q + "rope.dimension_count", U32, s["rotary"]),
    ]
    if s["rotation_version"] == 2:
        found.append((H + "tied_output", BOOL, True))
    found += [
        (H + "version", U32, s["rotation_version"]), (H + "block_size", U32, s["rotation_block"]),
        (H + "transform", STRING, "normalized-sylvester-walsh-hadamard"),
        (H + "axis", STRING, "input-last-dimension"), (H + "sign_mode", STRING, "explicit"),
        (H + "weight_names", ARRAY, (STRING, rotated)),
        (H + "sign_widths", ARRAY, (I32, widths)),
        (H + "sign_values", ARRAY, (I32, signs)),
        (H + "inverse_weight_names", ARRAY, (STRING, [ROTATED])),
        (H + "gdn_v_grouped", BOOL, s["grouped"] == "true"),
        (T + "model", STRING, "gpt2"), (T + "pre", STRING, "qwen35"),
        (T + "tokens", ARRAY, (STRING, tokens)),
        (T + "token_type", ARRAY, (I32, [1] * len(tokens))),
        (T + "merges", ARRAY, (STRING, [])),
        (T + "eos_token_id", U32, end), (T + "padding_token_id", U32, end), (T + "bos_token_id", U32, end),
        (T + "add_bos_token", BOOL, False),
        ("general.quantization_version", U32, 2), ("general.file_type", U32, PTQ),
    ]
    return found


def build(s, name):
    """Every byte of the file: the directory, then each payload at a multiple of 32 bytes."""
    tensors, seed = layout(s), int(s["seed"], 16)
    keys = pairs(s, name, tensors)
    out = b"GGUF" + struct.pack("<IQQ", VERSION, len(tensors), len(keys))
    out += b"".join(text(key) + stored(kind, value) for key, kind, value in keys)
    blob = b""
    for place, (tensor, storage, sizes) in enumerate(tensors):
        own = (seed + SEED_STEP * (place + 1)) & WORD or SEED_STEP
        data = payload(tensor, storage, sizes, own)
        out += text(tensor) + struct.pack(f"<I{len(sizes)}Q", len(sizes), *sizes)
        out += struct.pack("<IQ", storage, len(blob))
        blob += data + bytes(-len(data) % ALIGNMENT)
    return out + bytes(-len(out) % ALIGNMENT) + blob


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in settings():
        sys.exit(f"usage: hybrid_small.py <{'|'.join(settings())}> <file.gguf>")
    Path(sys.argv[2]).write_bytes(build(settings()[sys.argv[1]], sys.argv[1]))
