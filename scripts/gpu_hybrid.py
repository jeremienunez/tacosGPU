"""What a hybrid model asks of a card: its buffers, its kernels and their calls.

Computed from the keys and the tensors of a configuration record alone, by the shapes of
the kernels that research/hybrid/engine runs. docs of the lines: fixtures/hybrid/GPU_PLAN.md.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import struct

from hybrid_configuration import FLOATS, ROTATION, TERNARY, figures
from hybrid_directory import FAMILY

WORD = 4
# A block of a ternary table: 128 values, two planes of signs, one 16-bit scale.
BLOCK, SIGNS, SCALE = 128, 32, 2
# Activations: 32 share one step; a block of 128 is packed in nine rows of four words.
SHARED, PACKED = 32, 36
# Words before the tokens of a text: its place, a fault, the place after the piece of keys and values that
# receives the token, the place where this submission starts.
BEFORE = 4
# And one after them: the token chosen from the last place, an end of answer or a context that is full.
AFTER = 1
# Lanes of the kernels, the words of a choice: a score and its token, and the scores that one group of the
# first choice compares.
NARROW, MIDDLE, LANES, WIDE = 16, 64, 128, 256
CHOICE, SCORES = 2, 512
# What a head keeps beside its shares: their sum, and the place where it stands.
KEPT = 2
SHARING = 16  # lanes that share one row of a ternary table, where a plan names no other count


def groups(count, each):
    return -(-count // each)


def rounded(count, step):
    """`count`, or the next multiple of `step` above it."""
    return groups(count, step) * step


def bits(value):
    """A 32-bit float as the eight digits of its bits."""
    return struct.pack(">f", value).hex()


def read(keys):
    """The figures of a model, with what its rotation and its positions add."""
    f = figures(keys)
    f["fold"] = keys[ROTATION + "block_size"][1]
    f["grouped"] = int(keys.get(ROTATION + "gdn_v_grouped", (None, False))[1])
    f["epsilon"] = f"{keys[FAMILY + 'attention.layer_norm_rms_epsilon'][1]:08x}"
    f["widths"] = sorted({f[name] for name in ("embedding", "mixed", "inner", "feed_forward")})
    return f


def tables(tensors):
    """Each sort of tensor: name without its block, (storage, sizes, how many of them)."""
    sorts = {}
    for name, (storage, sizes) in tensors.items():
        short = name.split(".", 2)[2] if name.startswith("blk.") else name
        kept = sorts.setdefault(short, [storage, tuple(sizes), 0])
        if kept[:2] != [storage, tuple(sizes)]:
            raise ValueError(f"{name}: not the sizes of the other blocks")
        kept[2] += 1
    return {short: tuple(sort) for short, sort in sorts.items()}


def buffers(f, tensors, context, steps):
    """Every buffer but the keys and values: (part, name, how many, bytes of one)."""
    out = []
    for name, (storage, sizes, count) in tables(tensors).items():
        values = 1
        for size in sizes:
            values *= size
        if storage == TERNARY:
            blocks = values // BLOCK
            out.append(("weights", name + ":signs", count, blocks * SIGNS))
            out.append(("weights", name + ":scales", count, rounded(blocks * SCALE, WORD)))
        elif storage == FLOATS:
            out.append(("weights", name, count, values * WORD))
    out += [("weights", f"rotation:{width}", 1, width * WORD) for width in f["widths"]]
    recurrent = f["kinds"].count("R")
    out.append(("memories", "convolution", recurrent, (f["kernel"] - 1) * f["projected"] * WORD))
    out.append(("memories", "recurrent", recurrent, f["value_heads"] * f["state"] ** 2 * WORD))
    widest = f["widths"][-1]
    rows = {"hidden": f["embedding"], "normed": f["embedding"], "turned": widest,
            "packed": widest // BLOCK * PACKED, "projected": max(f["projected"], f["queries"]),
            "gates": max(f["feed_forward"], f["inner"]), "up": f["feed_forward"],
            "convolved": f["projected"], "rates": 2 * f["value_heads"], "reads": f["inner"],
            "mixed": max(f["inner"], f["mixed"]), "query": f["mixed"], "key": f["keys"],
            "value": f["keys"], "logits": f["vocabulary"],
            "winners": CHOICE * groups(f["vocabulary"], SCORES)}
    out += [("working", name, 1, values * WORD) for name, values in rows.items()]
    out.append(("context", "tokens", 1, (BEFORE + context + AFTER) * WORD))
    out.append(("context", "shares", 1, (context + KEPT) * f["heads"] * WORD))
    # The turn of each token of a submission, from the table of the core: a cosine and a sine a pair.
    out.append(("sent", "turns", 1, steps * f["rotary"] * WORD))
    out.append(("readers", "reader", 2, (1 + steps) * WORD))
    return out


def place(f):
    """The bytes of one place in one block, the blocks that keep it, and the step."""
    return 2 * f["keys"] * WORD, f["kinds"].count("A"), 1


def common(f):
    """The pipelines that every model has, hybrid or not: name -> (lanes, group memory in
    bytes, bindings, constants)."""
    return {
        # Its fourth binding is the fault of the text: squares that have no finite sum raise it.
        "norm": (LANES, LANES * WORD, 4, {"WIDTH": f["embedding"], "EPSILON": f["epsilon"]}),
        "shortlist": (WIDE, WIDE * CHOICE * WORD, 3, {"VOCABULARY": f["vocabulary"]}),
        "winner": (WIDE, WIDE * CHOICE * WORD, 2, {"GROUPS": groups(f["vocabulary"], SCORES)}),
        "next": (1, 0, 1, {}),
    }


def kernels(f, sharing=SHARING):
    """Each pipeline: name -> (lanes, group memory in bytes, bindings, constants)."""
    wide, head, state = f["embedding"], f["head"], f["state"]
    turn = {"HEAD": head, "ROTARY": f["rotary"], "EPSILON": f["epsilon"]}
    look = {"HEAD": head, "HEADS": f["heads"], "KEY_HEADS": f["kv_heads"], "CONTEXT": "context",
            "SCALE": bits(head ** -0.5)}
    shares = {name: look[name] for name in ("HEADS", "CONTEXT")}
    values = {name: value for name, value in look.items() if name != "SCALE"}
    fold = {"FOLD": f["fold"], "SCALE": bits(f["fold"] ** -0.5)}
    out = {
        "embedding": (LANES, 0, 4, {"WIDTH": wide}),
        "unfold": (WIDE, f["fold"] * WORD, 3, fold),
        "norm": common(f)["norm"],
        "fold": (WIDE, f["fold"] * WORD, 3, fold),
        "rates": (MIDDLE, MIDDLE * CHOICE * WORD, 6, {"WIDTH": wide}),
        "convolution": (LANES, 0, 4, {"CHANNELS": f["projected"], "TAPS": f["kernel"]}),
        "recurrence": (state, 2 * state * CHOICE * WORD, 4, {
            "STATE": state, "KEY_HEADS": f["key_heads"], "SCALE": bits(state ** -0.5),
            "EPSILON": f["epsilon"]}),
        "heads": (state, state * WORD, 4, {
            "STATE": state, "KEY_HEADS": f["key_heads"], "VALUE_HEADS": f["value_heads"],
            "GROUPED": f["grouped"], "EPSILON": f["epsilon"]}),
        "gate": (LANES, 0, 2, {"VALUES": f["feed_forward"]}),
        "queries": (head, head * WORD, 5, turn),
        "keys": (head, head * WORD, 6, {**turn, "KEY_HEADS": f["kv_heads"]}),
        "attention": (LANES, LANES * WORD, 6, look),
        "score": (LANES, 0, 4, look),
        "share": (LANES, LANES * WORD, 2, shares),
        "mix": (LANES, 0, 5, values),
        **{name: kernel for name, kernel in common(f).items() if name != "norm"},
    }
    for width in f["widths"]:
        # Its third binding is the fault of the text: a value that is not finite raises it.
        out[f"pack:{width}"] = (NARROW, 0, 3, {"VALUES": width})
    for kind, (columns, rows, add) in products(f).items():
        out[name_of(columns, rows, add)] = (LANES, LANES * WORD, 4, {
            "COLUMNS": columns, "ROWS": rows, "ADD": add, "SHARING": sharing})
    return out


def products(f):
    """The ternary products: what each one is for -> (columns, rows, added to its row)."""
    wide, hidden = f["embedding"], f["feed_forward"]
    return {"qkv": (wide, f["projected"], 0), "gates": (wide, f["inner"], 0),
            "recurrent": (f["inner"], wide, 1), "queries": (wide, f["queries"], 0),
            "keys": (wide, f["keys"], 0), "attention": (f["mixed"], wide, 1),
            "up": (wide, hidden, 0), "down": (hidden, wide, 1),
            "output": (wide, f["vocabulary"], 0)}


def name_of(columns, rows, add):
    return f"product:{columns}x{rows}" + ("+" if add else "")


def calls(f, sharing=SHARING):
    """The calls of one token, part by part: a list of (kernel, groups)."""
    wide, hidden, inner, mixed = (f[name] for name in ("embedding", "feed_forward", "inner", "mixed"))

    def turned(width):
        return [("fold", width // f["fold"]), (f"pack:{width}", groups(width, NARROW * SHARED))]

    def product(kind):
        columns, rows, add = products(f)[kind]
        return name_of(columns, rows, add), groups(rows, LANES // sharing)

    enter = [("norm", 1)] + turned(wide)
    return {
        "start": [("embedding", groups(wide, LANES)), ("unfold", wide // f["fold"])],
        "recurrent": enter + [product("qkv"), product("gates"), ("rates", f["value_heads"]),
                              ("convolution", groups(f["projected"], LANES)),
                              ("recurrence", f["value_heads"]), ("heads", f["value_heads"])]
        + turned(inner) + [product("recurrent")],
        "attention": enter + [product("queries"), product("keys"), product("keys"),
                              ("queries", f["heads"]), ("keys", f["kv_heads"]),
                              ("attention", f["heads"])] + turned(mixed) + [product("attention")],
        "feed_forward": enter + [product("up"), product("up"), ("gate", groups(hidden, LANES))]
        + turned(hidden) + [product("down")],
        "choice": enter + [product("output"), ("shortlist", groups(f["vocabulary"], SCORES)),
                           ("winner", 1)],
        "no_choice": [("next", 1)],
    }
