"""What the 1.7B asks of a card: its buffers, its kernels and their calls.

Computed from the figures of its configuration record alone. Its norms and the choice of a
token are the kernels of the hybrids. Its others follow the format of its weights, one sign
each, and its keys, laid by stripes. At 512 places the sizes are those of the first
plan of the browser, which crates/tacosgpu-web/tests/resident.rs keeps. The lines: fixtures/hybrid/GPU_PLAN.md.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
from gpu_hybrid import (AFTER, BEFORE, CHOICE, KEPT, LANES, MIDDLE, SCORES, WORD, common, groups,
                        rounded)

# A block of a binary table: 128 values, one plane of signs, one 16-bit scale.
BLOCK, BYTES = 128, 18
# What a table receives: for each four values eight sums, or planes of bits. The sums take the
# most, and the row has room for them under both rules.
FOUR, SUMS = 4, 8
# The values that share one scale, and what they keep beside their planes: a sum and a scale.
SHARED, BESIDE = 32, 2
# The rows of a text share one buffer, taken by pages of this many bytes. A zone of a shared
# buffer starts at a multiple of 256 bytes, where every card lets one start.
PAGE, ZONE = 65_536, 256
# Places that the keys keep together.
STRIPE = 32
# The dispatches of a product go by pairs of rows, at most so many groups on one axis.
AXIS, ROW = 512, 256


def read(path):
    """The figures of the configuration record."""
    f = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        what, *fields = line.split("\t")
        if what == "figures":
            f.update((name, int(value)) for name, value in (field.split("=") for field in fields))
        elif what == "epsilon":
            f["epsilon"] = fields[0]
        elif what == "attention":
            f["scale"] = dict(field.split("=") for field in fields)["scale"]
    f["queries"], f["keys"] = f["heads"] * f["head"], f["kv_heads"] * f["head"]
    return f


def tables(f):
    """The binary tables of one buffer each: name -> (columns, rows, how many, mode). The mode
    says what becomes of the values of its product: written, added to the row that receives
    them, or one half opened by the other."""
    wide, hidden, blocks = f["embedding"], f["feed_forward"], f["blocks"]
    return {"qkv": (wide, f["queries"] + 2 * f["keys"], blocks, 0),
            "out": (f["queries"], wide, blocks, 1),
            "gateUp": (wide, 2 * hidden, blocks, 2),
            "down": (hidden, wide, blocks, 1),
            "head": (wide, f["vocabulary"], 1, 0)}


def name_of(columns, rows, mode):
    return f"product:{columns}x{rows}" + ("", "+", ":gated")[mode]


def zones(f, context):
    """The rows that share a buffer, by the name of that buffer: (row, its bytes), in order."""
    wide, head = f["embedding"] * WORD, f["head"] * WORD
    widest = max(f["feed_forward"], f["embedding"], f["queries"])
    own = (("attn_norm.weight", wide), ("attn_q_norm.weight", head),
           ("attn_k_norm.weight", head), ("ffn_norm.weight", wide))
    gains = [(f"blk.{block}.{name}", size) for block in range(f["blocks"]) for name, size in own]
    arena = [("tokens", (BEFORE + context + AFTER) * WORD), ("hidden", wide),
             ("input", widest * WORD), ("projected", (f["queries"] + 2 * f["keys"]) * WORD),
             ("ready", widest // FOUR * SUMS * WORD), ("logits", f["vocabulary"] * WORD),
             ("winners", CHOICE * groups(f["vocabulary"], SCORES) * WORD),
             ("shares", f["heads"] * (context + KEPT) * WORD)]
    return {"gains": [*gains, ("output_norm.weight", wide)], "arena": arena}


def end(rows):
    """Where the last of these rows ends in the buffer that they share."""
    at = 0
    for _, size in rows:
        at = rounded(at, ZONE) + size
    return at


def buffers(f, context, steps):
    """Every buffer but the keys and values: (part, name, how many, bytes of one)."""
    # The kernels read four words at once: a table that ends short of four would lose its last scales.
    out = [("weights", name, count, rounded(rows * columns // BLOCK * BYTES, FOUR * WORD))
           for name, (columns, rows, count, _) in tables(f).items()]
    shared = zones(f, context)
    out.append(("weights", "gains", 1, end(shared["gains"])))
    out.append(("context", "turns", 1, context * f["head"] * WORD))
    out.append(("context", "arena", 1, rounded(end(shared["arena"]), PAGE)))
    out.append(("readers", "reader", 2, (1 + steps) * WORD))
    return out


def place(f):
    """The bytes of one place in one block, the blocks that keep it, and the step."""
    return 2 * f["keys"] * WORD, f["blocks"], STRIPE


def kernels(f, lanes):
    """Each pipeline: name -> (lanes, group memory in bytes, bindings, constants)."""
    heads = {"HEAD": f["head"], "HEADS": f["heads"], "KEY_HEADS": f["kv_heads"]}
    values = {**heads, "CONTEXT": "context"}
    scaled = {**values, "SCALE": f["scale"]}
    row, memory, together = LANES * WORD, MIDDLE * WORD, MIDDLE * FOUR
    out = {
        "embedding": (MIDDLE, 0, 3, {"WIDTH": f["embedding"], "VOCABULARY": f["vocabulary"]}),
        # The largest value of each four, the bytes, the planes, then what 32 values keep beside.
        "pack": (MIDDLE, 3 * memory + together // SHARED * BESIDE * WORD, 3, {}),
        "sums": (MIDDLE, 0, 3, {}),
        "positions": (MIDDLE, memory, 6, {**heads, "EPSILON": f["epsilon"]}),
        # The queries of a head, and the sum of the lanes. `mix` keeps nothing in its group.
        "attention": (LANES, 2 * row, 5, scaled), "score": (LANES, row, 4, scaled),
        "share": (LANES, row, 2, {name: values[name] for name in ("HEADS", "CONTEXT")}),
        "mix": (LANES, 0, 4, values),
        **common(f),
    }
    for columns, rows, _, mode in tables(f).values():
        out[name_of(columns, rows, mode)] = (MIDDLE, 2 * memory, 3, {
            "ROWS": rows, "WIDTH": columns // BLOCK, "MODE": mode, "LANES": lanes})
    return out


def calls(f, lanes):
    """The calls of one token, part by part: a list of (kernel, groups). `pack` is `sums`
    under the rule `float`."""
    def pack(width):
        return "pack", width // (MIDDLE * FOUR)

    def product(name):
        columns, rows, _, mode = tables(f)[name]
        count = groups(rows * lanes, 2 * MIDDLE)
        return name_of(columns, rows, mode), count if count <= AXIS else (ROW, groups(count, ROW))

    wide, hidden = pack(f["embedding"]), pack(f["feed_forward"])
    return {
        "start": [("embedding", f["embedding"] // MIDDLE)],
        "block": [("norm", 1), wide, product("qkv"), ("positions", f["heads"] + f["kv_heads"]),
                  ("attention", f["heads"]), pack(f["queries"]), product("out"),
                  ("norm", 1), wide, product("gateUp"), hidden, product("down")],
        "choice": [("norm", 1), wide, product("head"),
                   ("shortlist", groups(f["vocabulary"], SCORES)), ("winner", 1)],
        "no_choice": [("next", 1)],
    }
