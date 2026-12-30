#!/usr/bin/env python3
"""Record what happens inside the first recurrent block and the first block of attention.

A record of states holds what each block gives. The operators of the engine are judged
one at a time, so this record holds what enters and what leaves each of them, for every
token of the recorded text, as the token-by-token writing of hybrid_steps.py computes
it. It comes from the very session whose states agree with the first writing.

Under the rule `int8`, a 32-bit path may round the other way a value that sits within
its own noise of a tie. The lines `ties` list the roundings that come within the bound
`near_tie` of one: there, and nowhere else, a path may give the neighbouring step.
hybrid_records.py writes these records; fixtures/hybrid/README.md describes the lines.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import struct

from hybrid_compare import WITHIN, Refused, bound_of

# The small models whose parts are recorded, and the bound that says what a near tie is.
TRACED = ("a",)
NEAR = "near_tie"
INTO, TIES = "into.", "ties."
HEADER = ("# What enters and leaves each operator of two blocks of the small hybrid model {}, rule {}.",
          "# Written by scripts/hybrid_records.py from fixtures/hybrid/models.tsv: do not edit by hand.",
          "# The lines and their fields are described in fixtures/hybrid/README.md.")
# Tables of one block that receive the same row: the first is recorded, the others must agree.
SAME = (("attn_qkv.weight", "attn_gate.weight"), ("attn_q.weight", "attn_k.weight", "attn_v.weight"))
# The rows that a block rounds, in the order of the graph, and the tables that receive each.
ROUNDED = (("entered", SAME), ("left", (("ssm_out.weight",), ("attn_output.weight",))),
           ("fed", (("ffn_gate.weight", "ffn_up.weight"),)), ("widened", (("ffn_down.weight",),)))
LAST = "scored"


def near():
    """How close to a tie a rounding must be to be listed, in steps."""
    return bound_of(NEAR, WITHIN)[2]


def first(model, recurrent):
    """The first block of a kind."""
    return next(block for block in range(model.layers) if model.recurrent(block) == recurrent)


def wanted(model):
    """The name of each part, and the name under which the session kept it."""
    r, t = first(model, True), first(model, False)
    own = lambda name, block: (f"{name}.{block}", f"{name}.{block}")
    table = lambda name, block, end: (f"{name}.{block}", f"{INTO}blk.{block}.{end}")
    # Two value heads that read the same key head, or the first head alone.
    heads = sorted({0, model.key_heads % model.value_heads})
    return ([table("entered", r, "attn_qkv.weight")]
            + [own(name, r) for name in ("mixed", "conv", "write", "forget")]
            + [own("cells", f"{r}.{head}") for head in heads]
            + [own("read", r), own("gated", r), table("left", r, "ssm_out.weight"), own("mixer", r),
               table("entered", t, "attn_q.weight"), own("gated", t),
               table("left", t, "attn_output.weight"), own("mixer", t)])


def lines(name, label, facts):
    """The lines of a record of parts, from what a traced session kept."""
    model, kept = facts["shape"], facts["kept"]
    for block in range(model.layers):
        for group in SAME:
            rows = [kept[f"{INTO}blk.{block}.{end}"] for end in group if f"{INTO}blk.{block}.{end}" in kept]
            if any(row != rows[0] for row in rows):
                raise Refused(f"model {name}, block {block}: {group} do not receive the same row")
    word = lambda value: struct.pack(">f", value).hex()
    out = [line.format(name, label) for line in HEADER]
    out.append(f"model\t{name}\tbytes={facts['bytes']}\tsha256={facts['sha256']}")
    out.append(f"activation\t{label}")
    out.append(f"text\t{','.join(map(str, facts['text']))}")
    for part, source in wanted(model):
        values = kept[source]
        out.append(f"part\t{part}\t{len(values)}\t{''.join(map(word, values))}")
        if source.startswith(INTO):
            ties = kept[TIES + source[len(INTO):]]
            out.append(f"ties\t{part}\t{len(ties)}\t{','.join(map(str, ties)) or '-'}")
    return out


def listed(facts):
    """How many roundings of the recorded parts are listed as near ties, and of how many."""
    kept, parts = facts["kept"], [source for _, source in wanted(facts["shape"]) if source.startswith(INTO)]
    return sum(len(kept[TIES + source[len(INTO):]]) for source in parts), sum(len(kept[source]) for source in parts)


def session(name, facts):
    """The lines `near` of a record of states: for each row that a session rounds, the
    roundings that come near a tie over the text and the generated tokens, each with its
    place, counted through the tokens, and the level that the reference gave it."""
    model, ties, out = facts["shape"], facts["ties"], []
    rows = [(f"{site}.{block}", [f"blk.{block}.{end}" for end in group if f"blk.{block}.{end}" in ties])
            for block in range(model.layers) for site, groups in ROUNDED for group in groups]
    for site, tables in rows + [(LAST, [model.output] if model.output in ties else [])]:
        if any(ties[table] != ties[tables[0]] for table in tables):
            raise Refused(f"model {name}, {site}: {tables} do not round the same row alike")
        for found in [ties[table] for table in tables[:1]]:
            listed = ",".join(f"{place}:{level}" for place, level in found) or "-"
            out.append(f"near\t{site}\t{len(found)}\t{listed}")
    return out
