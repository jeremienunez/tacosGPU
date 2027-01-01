"""Which buffer each call of a model receives, at which binding of its kernel.

The calls themselves, with their groups, are in gpu_hybrid.py and gpu_dense.py: both lists
follow the same order, and of() refuses them when they do not. The names of the buffers are those of
the record; a tensor is named without its block, and a row that shares a buffer comes after the
name of that buffer: `arena:hidden`. `kv` is a piece of the keys and values: the one that
receives the token for `keys` and `positions`, each one in turn for `score` and `mix`.

Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
# When a text holds several pieces, `score` and `mix` run on each of them and `share` once
# between the two, in the place of `attention`.
PIECES = "pieces"
SEVERAL = ("score", "share", "mix")


def table(name):
    return name + ":signs", name + ":scales"


def product(name, given):
    """A ternary table against the packed row."""
    return ("packed", *table(name), given)


def turned(row, width):
    """A row turned, then rounded and packed for the tables that follow."""
    return [(row, f"rotation:{width}", "turned"), ("turned", "packed", "tokens")]


def entered(gain, width):
    return [("hidden", gain, "normed", "tokens"), *turned("normed", width)]


def hybrid(f, tied):
    """The buffers of each call, part by part, in the order of gpu_hybrid.calls. A list of
    names takes the bindings from 0 on; a dictionary gives its own."""
    wide = f["embedding"]
    output = "token_embd.weight" if tied else "output.weight"
    return {
        "start": [("tokens", *table("token_embd.weight"), "normed"),
                  ("normed", f"rotation:{wide}", "hidden")],
        "recurrent": [
            *entered("attn_norm.weight", wide),
            product("attn_qkv.weight", "projected"), product("attn_gate.weight", "gates"),
            ("normed", "ssm_alpha.weight", "ssm_beta.weight", "ssm_a", "ssm_dt.bias", "rates"),
            ("projected", "ssm_conv1d.weight", "convolution", "convolved"),
            ("convolved", "rates", "recurrent", "reads"),
            ("reads", "gates", "ssm_norm.weight", "mixed"),
            *turned("mixed", f["inner"]), product("ssm_out.weight", "hidden")],
        "attention": [
            *entered("attn_norm.weight", wide),
            product("attn_q.weight", "projected"), product("attn_k.weight", "key"),
            product("attn_v.weight", "value"),
            ("tokens", "projected", "attn_q_norm.weight", "turns", "query"),
            {0: "tokens", 1: "key", 2: "attn_k_norm.weight", 3: "turns", 5: "value", 6: "kv"},
            ("tokens", "query", "projected", "kv", "shares", "mixed"),
            *turned("mixed", f["mixed"]), product("attn_output.weight", "hidden")],
        "feed_forward": [
            *entered("post_attention_norm.weight", wide),
            product("ffn_gate.weight", "gates"), product("ffn_up.weight", "up"),
            ("gates", "up"), *turned("gates", f["feed_forward"]),
            product("ffn_down.weight", "hidden")],
        "choice": [*entered("output_norm.weight", wide), product(output, "logits"),
                   ("tokens", "logits", "winners"), {0: "tokens", 2: "winners"}],
        "no_choice": [("tokens",)],
        PIECES: [{0: "tokens", 1: "query", 3: "kv", 4: "shares"}, {0: "tokens", 4: "shares"},
                 {0: "tokens", 2: "projected", 3: "kv", 4: "shares", 5: "mixed"}],
    }


def dense():
    """The same for the 1.7B, in the order of gpu_dense.calls."""
    tokens, hidden, row, projected, ready, logits, winners, shares = (
        "arena:" + name for name in
        ("tokens", "hidden", "input", "projected", "ready", "logits", "winners", "shares"))

    def through(table, into):
        """The row that a table takes, brought to its form, then the table."""
        return [(row, ready, tokens), (ready, table, into)]

    def entered(gain, table, into):
        return [(hidden, "gains:" + gain, row, tokens), *through(table, into)]
    return {
        "start": [(tokens, "head", hidden)],
        "block": [
            *entered("attn_norm.weight", "qkv", projected),
            (tokens, projected, "gains:attn_q_norm.weight", "gains:attn_k_norm.weight", "turns", "kv"),
            (tokens, projected, "kv", shares, row), *through("out", hidden),
            *entered("ffn_norm.weight", "gateUp", row), *through("down", hidden)],
        "choice": [*entered("output_norm.weight", "head", logits),
                   (tokens, logits, winners), {0: tokens, 2: winners}],
        "no_choice": [(tokens,)],
        PIECES: [{0: tokens, 1: projected, 2: "kv", 3: shares}, {0: tokens, 3: shares},
                 {0: tokens, 2: "kv", 3: shares, 4: row}],
    }


def of(plan):
    """One line for each part of the work of one model of gpu_plan.py: its calls in order, as
    `kernel=binding:buffer,...`."""
    made = {**plan.calls, PIECES: [(kernel, None) for kernel in SEVERAL]}
    bound = dense() if "block" in made else hybrid(plan.figures, "output.weight" not in plan.tensors)
    out = []
    for part, given in bound.items():
        if len(given) != len(made[part]):
            raise ValueError(f"{part}: {len(given)} lists of buffers for {len(made[part])} calls")
        written = []
        for (kernel, _), buffers in zip(made[part], given):
            pairs = buffers if isinstance(buffers, dict) else dict(enumerate(buffers))
            if len(pairs) != plan.kernels[kernel][2]:
                raise ValueError(f"{part}, {kernel}: not the bindings of its kernel")
            written.append(f"{kernel}=" + ",".join(f"{at}:{buffer}" for at, buffer in pairs.items()))
        out.append("\t".join(("binds", plan.name, part, " ".join(written))))
    return out
