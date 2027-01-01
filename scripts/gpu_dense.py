"""What the 1.7B asks of a card: its buffers, its kernels and their calls.

Computed from the figures of its configuration record alone, by the shapes of the
kernels of web/gpu. At 512 places the sizes are those of the plan that
crates/tacosgpu-web/src/resident.rs froze. The lines: fixtures/hybrid/GPU_PLAN.md.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
from gpu_growth import rounded
from gpu_hybrid import AFTER, BEFORE, KEPT, LANES, MIDDLE, WORD, groups

# A block of a binary table: 128 values, one plane of signs, one 16-bit scale.
BLOCK, BYTES = 128, 18
# Activations: 128 are packed in eight rows of signs and magnitudes, a row of steps and
# a row of sums, four words each. The floats take eight sums for each four values.
PACKED, FOUR, SUMS = 160, 4, 8
# The working rows share one buffer, taken by pages of this many bytes.
PAGE = 65_536
# Scores that one group of the first choice compares, and places that the keys keep together.
SCORES, STRIPE = 512, 32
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
    """The binary tables of one buffer each: name -> (rows, blocks in a row, how many)."""
    wide, hidden, blocks = f["embedding"], f["feed_forward"], f["blocks"]
    return {"qkv": (f["queries"] + 2 * f["keys"], wide // BLOCK, blocks),
            "out": (wide, f["queries"] // BLOCK, blocks),
            "gateUp": (2 * hidden, wide // BLOCK, blocks),
            "down": (wide, hidden // BLOCK, blocks),
            "head": (f["vocabulary"], wide // BLOCK, 1)}


def arena(f, context):
    """The rows that every kernel works in: (name, where it starts, bytes), then the bytes
    of the whole before the page."""
    hidden, out, at = f["feed_forward"], [], 0
    rows = (("before", BEFORE * WORD), ("tokens", (context + AFTER) * WORD), ("hidden", f["embedding"] * WORD),
            ("x", hidden * WORD), ("tmp", (f["queries"] + 2 * f["keys"]) * WORD),
            ("packed", hidden // BLOCK * PACKED), ("lut", hidden // FOUR * SUMS * WORD),
            ("logits", f["vocabulary"] * WORD), ("winners", groups(f["vocabulary"], SCORES) * WORD),
            ("shares", f["heads"] * (context + KEPT) * WORD))
    for name, size in rows:
        at = rounded(at, FOUR * WORD) if name == "packed" else at
        out.append((name, at, size))
        at += size
    return out, at


def buffers(f, context, steps):
    """Every buffer but the keys and values: (part, name, how many, bytes of one)."""
    # The kernels read four words at once: a table that ends short of four would lose its last scales.
    out = [("weights", name, count, rounded(rows * width * BYTES, FOUR * WORD))
           for name, (rows, width, count) in tables(f).items()]
    gains = f["blocks"] * 2 * (f["embedding"] + f["head"]) + f["embedding"]
    out.append(("weights", "gains", 1, gains * WORD))
    out.append(("context", "turns", 1, context * f["head"] * WORD))
    out.append(("context", "arena", 1, rounded(arena(f, context)[1], PAGE)))
    out.append(("readers", "reader", 2, (1 + steps) * WORD))
    return out


def place(f):
    """The bytes of one place in one block, the blocks that keep it, and the step."""
    return 2 * f["keys"] * WORD, f["blocks"], STRIPE


def kernels(f, lanes):
    """Each pipeline: name -> (lanes, group memory in bytes, bindings, constants)."""
    wide = {"WIDTH": f["embedding"], "HEAD": f["head"], "EPSILON": f["epsilon"]}
    look = {"HEAD": f["head"], "HEADS": f["heads"], "KEY_HEADS": f["kv_heads"],
            "CONTEXT": "context", "SCALE": f["scale"]}
    shares = {name: look[name] for name in ("HEADS", "CONTEXT")}
    values = {name: value for name, value in look.items() if name != "SCALE"}
    row, memory = LANES * WORD, MIDDLE * WORD
    out = {
        "embed": (MIDDLE, 0, 5, {"WIDTH": f["embedding"], "VOCABULARY": f["vocabulary"]}),
        "attNorm": (LANES, row, 5, wide), "ffnNorm": (LANES, row, 5, wide),
        # The largest value of each four, the bytes, the planes, then a sum and a step for
        # each of the eight units of a group.
        "quantize": (MIDDLE, 3 * memory + 2 * SUMS * WORD, 5, {}), "prepareF32": (MIDDLE, 0, 5, {}),
        "rotate": (MIDDLE, row, 5, {**wide, "HEADS": f["heads"], "KEY_HEADS": f["kv_heads"]}),
        "attention": (LANES, 2 * row, 5, look), "score": (LANES, row, 5, look),
        "share": (LANES, row, 5, shares), "mix": (LANES, 0, 5, values),
        "shortlist": (LANES, row, 5, {"VOCABULARY": f["vocabulary"]}),
        "choose": (LANES, row, 5, {"GROUPS": groups(f["vocabulary"], SCORES)}),
        "advance": (1, 0, 5, {}),
    }
    for name, (rows, width, _) in tables(f).items():
        mode = {"qkv": 0, "out": 1, "down": 1, "head": 2, "gateUp": 3}[name]
        out[name] = (MIDDLE, 2 * memory, 5, {"ROWS": rows, "WIDTH": width, "MODE": mode,
                                              "LANES": lanes, "INTEGER": "activation"})
    return out


def calls(f, lanes):
    """The calls of one token, part by part: a list of (kernel, groups)."""
    def pack(width):
        return "pack", width // (MIDDLE * FOUR)

    def product(name):
        count = groups(tables(f)[name][0] * lanes, 2 * MIDDLE)
        return name, count if count <= AXIS else (ROW, groups(count, ROW))

    wide, hidden = pack(f["embedding"]), pack(f["feed_forward"])
    return {
        "start": [("embed", f["embedding"] // MIDDLE)],
        "block": [("attNorm", 1), wide, product("qkv"), ("rotate", f["heads"] + f["kv_heads"]),
                  ("attention", f["heads"]), wide, product("out"), ("ffnNorm", 1), wide,
                  product("gateUp"), hidden, product("down")],
        "choice": [("attNorm", 1), wide, product("head"),
                   ("shortlist", groups(f["vocabulary"], SCORES)), ("choose", 1)],
        "no_choice": [("advance", 1)],
    }
