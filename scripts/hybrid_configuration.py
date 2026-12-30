#!/usr/bin/env python3
"""Record what the directory of a hybrid model fixes, and what its reader must find.

    hybrid_configuration.py <name> <file.gguf> <directory>

writes <directory>/configuration_<name>.tsv from the start of a model file: the keys
and the tensors as hybrid_directory.py gives them, then what follows from them alone:
the figures, the kind of each block, the tables of positions, the rows of signs, the
lengths of the states and of the working row. `expected` computes that second part
again from the first, so a record is checked without its file. The small models are
recorded from the files that hybrid_small.py builds. fixtures/hybrid/README.md
describes the lines and docs/HYBRID.md the lengths.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import hashlib
import sys
from pathlib import Path

import hybrid_small
import position_mirror
from hybrid_directory import FAMILY, TOKENS, given, header, header_of, read_given
from operator_float32 import fingerprint, from_bits

ROTATION = "prism.hadamard."
LOOKUP, OUTPUT, FINAL = "token_embd.weight", "output.weight", "output_norm.weight"
TERNARY, FLOATS = "PTQ1_0", "F32"
COUNTS = {"blocks": "block_count", "trained_context": "context_length", "embedding": "embedding_length",
          "feed_forward": "feed_forward_length", "heads": "attention.head_count",
          "kv_heads": "attention.head_count_kv", "head": "attention.key_length",
          "rotary": "rope.dimension_count", "kernel": "ssm.conv_kernel", "state": "ssm.state_size",
          "key_heads": "ssm.group_count", "value_heads": "ssm.time_step_rank",
          "interval": "full_attention_interval"}
# The context that a line of lengths is written for, beside one token and the trained context.
USUAL_CONTEXT = 4096
PARTS = 3
# How the lines that a record is given start: the others are computed from them.
GIVEN = ("#", "file\t", "key\t", "tensor\t")


def figures(keys):
    """The counts that the keys declare, and those that follow from them."""
    f = {short: keys[FAMILY + name][1] for short, name in COUNTS.items()}
    f["vocabulary"] = keys[TOKENS][1]
    f["queries"], f["keys"] = 2 * f["head"] * f["heads"], f["head"] * f["kv_heads"]
    f["mixed"], f["inner"] = f["head"] * f["heads"], f["state"] * f["value_heads"]
    f["projected"] = 2 * f["state"] * f["key_heads"] + f["inner"]
    f["kinds"] = "".join("R" if (block + 1) % f["interval"] else "A" for block in range(f["blocks"]))
    return f


def census(f, tied):
    """Every tensor that the file must hold: name -> (storage, sizes, input first)."""
    wide, hidden, heads = f["embedding"], f["feed_forward"], f["value_heads"]
    found = {LOOKUP: (TERNARY, [wide, f["vocabulary"]]), FINAL: (FLOATS, [wide])}
    if not tied:
        found[OUTPUT] = (TERNARY, [wide, f["vocabulary"]])
    shared = {"attn_norm.weight": (FLOATS, [wide]), "post_attention_norm.weight": (FLOATS, [wide]),
              "ffn_gate.weight": (TERNARY, [wide, hidden]), "ffn_up.weight": (TERNARY, [wide, hidden]),
              "ffn_down.weight": (TERNARY, [hidden, wide])}
    kinds = {"A": {"attn_q.weight": (TERNARY, [wide, f["queries"]]),
                   "attn_k.weight": (TERNARY, [wide, f["keys"]]), "attn_v.weight": (TERNARY, [wide, f["keys"]]),
                   "attn_q_norm.weight": (FLOATS, [f["head"]]), "attn_k_norm.weight": (FLOATS, [f["head"]]),
                   "attn_output.weight": (TERNARY, [f["mixed"], wide])},
             "R": {"attn_qkv.weight": (TERNARY, [wide, f["projected"]]),
                   "attn_gate.weight": (TERNARY, [wide, f["inner"]]),
                   "ssm_conv1d.weight": (FLOATS, [f["kernel"], f["projected"]]),
                   "ssm_alpha.weight": (FLOATS, [wide, heads]), "ssm_beta.weight": (FLOATS, [wide, heads]),
                   "ssm_dt.bias": (FLOATS, [heads]), "ssm_a": (FLOATS, [heads]),
                   "ssm_norm.weight": (FLOATS, [f["state"]]), "ssm_out.weight": (TERNARY, [f["inner"], wide])}}
    for block, kind in enumerate(f["kinds"]):
        found.update({f"blk.{block}.{name}": sort for name, sort in {**shared, **kinds[kind]}.items()})
    return found


def moving(sections, pair):
    """Whether a pair turns with the position of a text token: the fourth position, which
    stays at 0, takes the pairs that the three sections of the first ones leave."""
    part = pair % sum(sections)
    return part < PARTS * sections[part % PARTS]


def lengths(f, context):
    """How many 32-bit values a session keeps for a context, and how many a block works in."""
    held = {"R": (f["kernel"] - 1) * f["projected"] + f["value_heads"] * f["state"] * f["state"],
            "A": 2 * f["keys"] * context}
    turned = max(f["embedding"], f["feed_forward"], f["mixed"], f["inner"])
    gains = max(f["embedding"], f["head"], f["state"])
    rows = {"A": f["queries"] + 2 * f["keys"] + f["rotary"] + context + f["mixed"],
            "R": f["projected"] + f["inner"] + 2 * f["value_heads"] + f["state"] + 2 * f["inner"]}
    working = 2 * f["embedding"] + turned + 2 * f["feed_forward"] + gains + max(rows[kind] for kind in set(f["kinds"]))
    return sum(held[kind] for kind in f["kinds"]), working


def expected(lines):
    """What a reader must find, from the keys and the tensors of a record alone."""
    keys, tensors = read_given(lines)
    f, key = figures(keys), lambda name, default=None: keys.get(ROTATION + name, (None, default))[1]
    tied = key("tied_output", False)
    if tensors != census(f, tied) or (key("version") == 2) != tied:
        raise ValueError("the tensors are not those that the keys call for")
    rotated = sorted(name for name, (storage, _) in tensors.items() if storage == TERNARY and name != LOOKUP)
    if sorted(key("weight_names")) != rotated or key("inverse_weight_names") != [LOOKUP]:
        raise ValueError("the rotated tables are not the ternary tables of the file")
    sections, base = keys[FAMILY + "rope.dimension_sections"][1], keys[FAMILY + "rope.freq_base"][1]
    pairs = range(f["rotary"] // 2)
    if sum(sections) != len(pairs) or f["heads"] % f["kv_heads"] or f["value_heads"] % f["key_heads"]:
        raise ValueError("the heads or the sections of the positions do not fit")
    signs, at = {}, 0
    for width in key("sign_widths"):
        signs[width], at = key("sign_values")[at:at + width], at + width
    if at != len(key("sign_values")) or len(signs) != len(key("sign_widths")):
        raise ValueError("the signs do not fill their widths")
    out = ["\t".join(["figures"] + [f"{name}={f[name]}" for name in
                                    ("blocks", "embedding", "feed_forward", "vocabulary", "trained_context")]),
           f"epsilon\t{keys[FAMILY + 'attention.layer_norm_rms_epsilon'][1]:08x}",
           "\t".join(["attention"] + [f"{name}={f[name]}" for name in ("heads", "kv_heads", "head", "queries", "keys", "mixed")]),
           "\t".join(["recurrent"] + [f"{name}={f[name]}" for name in ("kernel", "state", "key_heads", "value_heads", "projected", "inner")]),
           f"kinds\tinterval={f['interval']}\t{f['kinds']}",
           f"positions\trotary={f['rotary']}\tfreq_base={base:08x}\tsections={','.join(map(str, sections))}"
           f"\tmoving={sum(moving(sections, pair) for pair in pairs)}"]
    plan = position_mirror.plan(f["rotary"], from_bits(base))
    for position in sorted({0, 1, 2, f["trained_context"] - 1}):
        entries = position_mirror.table(plan, position)
        for pair in pairs:
            if not moving(sections, pair):
                entries[2 * pair:2 * pair + 2] = [1.0, 0.0]
        out.append(f"table\t{position}\tfnv:{fingerprint(entries):016x}")
    out.append(f"rotation\tversion={key('version')}\ttied={str(tied).lower()}\tblock={key('block_size')}"
               f"\tgrouped={str(key('gdn_v_grouped', False)).lower()}\tfolded={len(rotated)}\tinverse=1")
    for role in ("embedding", "mixed", "inner", "feed_forward"):
        out.append(f"signs\t{role}\twidth={f[role]}\tfnv:{fingerprint([float(sign) for sign in signs[f[role]]]):016x}")
    out.append(f"output\t{LOOKUP if tied else OUTPUT}")
    for context in sorted({1, min(USUAL_CONTEXT, f["trained_context"]), f["trained_context"]}):
        session, working = lengths(f, context)
        out.append(f"lengths\tcontext={context}\tsession={session}\tworking={working}")
    return out + [f"census\ttensors={len(tensors)}"]


def record(name, pairs, tensors, source):
    first = [f"# What the directory of the hybrid model {name} fixes, then what its reader must find.",
             "# Written by scripts/hybrid_configuration.py: do not edit by hand.",
             "# The lines and their fields are described in fixtures/hybrid/README.md.",
             source] + given(pairs, tensors)
    return first + expected(first)


def small():
    """The records of the small models: file name -> lines."""
    out = {}
    for name, settings in hybrid_small.settings().items():
        data = hybrid_small.build(settings, name)
        source = f"file\thybrid-small-{name}\t{len(data)}\t{hashlib.sha256(data).hexdigest()}"
        out[f"configuration_{name}.tsv"] = record(name, *header(data), source)
    return out


def stale(directory):
    """The first record of a directory whose second part is not what its first part calls for."""
    for path in sorted(directory.glob("configuration_*.tsv")):
        kept = path.read_text(encoding="utf-8").splitlines()
        first = [line for line in kept if line.startswith(GIVEN)]
        try:
            fresh = first + expected(first)
        except (KeyError, ValueError) as why:
            return f"{path}: {why}"
        if kept != fresh:
            return f"{path} does not hold what its keys and its tensors call for"
    return ""


def main():
    name, path, directory = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        for part in iter(lambda: file.read(1 << 24), b""):
            digest.update(part)
    source = f"file\t{path.name}\t{path.stat().st_size}\t{digest.hexdigest()}"
    lines = record(name, *header_of(path), source)
    (directory / f"configuration_{name}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"hybrid_configuration.py: {len(lines)} lines for {path.name}")


if __name__ == "__main__":
    main()
