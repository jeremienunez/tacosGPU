"""Which buffer each call of a model receives, at which binding of its kernel.

The calls themselves, with their groups, are in gpu_hybrid.py and gpu_dense.py: both lists
follow the same order, and lines() refuses them when they do not. The names of the buffers are those of
the record; a tensor is named without its block. `kv` is a piece of the keys and values:
the one that receives the token for `keys`, each one in turn for `score` and `mix`.

Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
from gpu_hybrid import calls, kernels

# When a text holds several pieces, `score` and `mix` run on each of them and `share` once
# between the two, in the place of `attention`.
PIECES = "pieces"
SEVERAL = ("score", "share", "mix")
# The kernels of the 1.7B share one list of bindings: its rows are in one arena, and each call has a
# table. Outside the blocks the first places of `kv` are bound, and no kernel reads them.
TABLES = {"start": ["head"], "block": ["qkv"] * 6 + ["out"] + ["gateUp"] * 4 + ["down"],
          "choice": ["head"] * 5, "no_choice": ["head"], PIECES: ["qkv"] * 3}


def table(name):
    return name + ":signs", name + ":scales"


def product(name, given):
    """A ternary table against the packed row."""
    return ("packed", *table(name), given)


def turned(row, width):
    """A row turned, then rounded and packed for the tables that follow."""
    return [(row, f"rotation:{width}", "turned"), ("turned", "packed", "tokens")]


def entered(gain, width):
    return [("hidden", gain, "normed"), *turned("normed", width)]


def parts(f, tied):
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


def lines(name, f, tensors):
    """One line for each part: its calls in order, as `kernel=binding:buffer,...`."""
    made, known = calls(f), kernels(f)
    made[PIECES] = [(kernel, f["heads"]) for kernel in SEVERAL]
    out = []
    for part, bound in parts(f, "output.weight" not in tensors).items():
        if len(bound) != len(made[part]):
            raise ValueError(f"{part}: {len(bound)} lists of buffers for {len(made[part])} calls")
        written = []
        for (kernel, _), buffers in zip(made[part], bound):
            pairs = buffers if isinstance(buffers, dict) else dict(enumerate(buffers))
            if len(pairs) != known[kernel][2]:
                raise ValueError(f"{part}, {kernel}: not the bindings of its kernel")
            written.append(f"{kernel}=" + ",".join(f"{at}:{buffer}" for at, buffer in pairs.items()))
        out.append("\t".join(("binds", name, part, " ".join(written))))
    return out


def shared(name, calls):
    """The same lines for the 1.7B."""
    out = []
    for part, tables in TABLES.items():
        made = SEVERAL if part == PIECES else [kernel for kernel, _ in calls[part]]
        if len(made) != len(tables):
            raise ValueError(f"{part}: {len(tables)} tables for {len(made)} calls")
        written = [f"{kernel}=0:arena,1:{table},2:gains,3:turns,4:kv" for kernel, table in zip(made, tables)]
        out.append("\t".join(("binds", name, part, " ".join(written))))
    return out


def of(plan):
    """The lines of one model of gpu_plan.py, dense or hybrid."""
    if plan.calls.keys() >= {"block"}:
        return shared(plan.name, plan.calls)
    return lines(plan.name, plan.figures, plan.tensors)
