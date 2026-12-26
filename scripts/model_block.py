#!/usr/bin/env python3
"""Write, or check, what one block gives for one token of the small model.

The file of the small model is the one of model_weights.py, built through the same
reading of its manifest and under the same limit of values. This script multiplies each
table by a row, takes three tokens through the two blocks, each token seeing those
before it, and gives the output scores of each. Every step is a mirror in Python, each
result held against exact arithmetic: block_mirror.py and block_exact.py. No Rust code
is used. The Rust tests B01 to B06 build the same file and compare. See docs/BLOCK.md.

    model_block.py --write <file.tsv>
    model_block.py --check <file.tsv>

The manifest is the one of the small model: none is taken from the command line. Needs
Python 3.9 and nothing else.
"""
import argparse
import sys
from pathlib import Path

import attention_mirror
import block_exact
import block_mirror
import model_weights
import position_exact_rotary as rotary_exact
import position_mirror
from block_orders import written_rows
from model_memory import read_lines
from operator_float32 import fingerprint, from_bits, uniform
from operator_mirror import Refused
from operator_oracle import field
from oracle_gguf import fnv1a64

MANIFEST = model_weights.FIXTURES / "configuration" / "small_manifest.tsv"
HEADER = [
    "# What one block gives for one token of the small model: products, steps and scores.",
    "# Written by scripts/model_block.py from small_manifest.tsv: do not edit by hand.",
    "# Lines and fields are described in fixtures/block/README.md.",
]
TOKENS_TABLE, OUTPUT_GAINS = "token_embd.weight", "output_norm.weight"
IN_A_BLOCK = ("attn_norm", "attn_q", "attn_k", "attn_v", "attn_q_norm", "attn_k_norm",
              "attn_output", "ffn_norm", "ffn_gate", "ffn_up", "ffn_down")
# The row of each product is drawn between -1 and 1, one seed per table.
ROW_SEED_STEP, ROW_LOW, ROW_HIGH = 0xC2B2AE35, "bf800000", "3f800000"
# Where the three tokens of the text are: a position is not a place among the rows.
POSITIONS = (0, 3, 11)
# Two more tokens in front of the first block, each seeing the three of the text: the row
# of token 1 at the largest position that 32 bits hold, and a state of zeros.
EDGES = (("last-position", 0xFFFFFFFF), ("zeros", 12))


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"model_block.py: {message}")


def keep(measured, found):
    for name, distance in found.items():
        block_exact.note(measured, name, distance)


def figures_of(record):
    """The figures and the two plans that the record of the configuration states, the
    count of blocks, and what the exact check of the plan of the positions gives."""
    stated = model_weights.stated
    counts = {name: int(value) for name, value in (pair.split("=") for pair in stated(record, "figures"))}
    words = dict(pair.split("=") for pair in stated(record, "positions"))
    freq_base = from_bits(int(words["freq_base"], 16))
    scaling = position_mirror.Yarn(from_bits(int(words["factor"], 16)), int(words["original_context"]))
    rotary = position_mirror.plan(counts["head"], freq_base, scaling)
    _, _, power, slower = rotary_exact.check_plan(counts["head"], freq_base, scaling, rotary)
    heads = attention_mirror.plan(counts["heads"], counts["kv_heads"], counts["head"])
    epsilon = from_bits(int(stated(record, "epsilon")[0], 16))
    figures = block_mirror.Figures(counts["embedding"], counts["feed_forward"], epsilon, heads, rotary)
    return figures, counts["blocks"], power, slower


def prints(found):
    """The fingerprints of what a step leaves: the state, the key and the value."""
    return (f"\tstate=fnv:{fingerprint(found.state):016x}\tkey=fnv:{fingerprint(found.key_turned):016x}"
            f"\tvalue=fnv:{fingerprint(found.value):016x}")


def product_lines(views, measured):
    """Each table by a drawn row, then the table of tokens by the five rows that tell
    the sum of products from the other ways to add."""
    out = []
    tables = [(name, view) for name, view in views.items() if isinstance(view, tuple)]
    for place, (name, table) in enumerate(tables):
        seed = ROW_SEED_STEP * (place + 1) & 0xFFFFFFFF
        row = uniform(table[0][1], seed, from_bits(int(ROW_LOW, 16)), from_bits(int(ROW_HIGH, 16)))
        result = block_mirror.product(table, row)
        block_exact.note(measured, "product", block_exact.check_product(name, table, row, result))
        out.append(f"product\t{name}\tdraw:{len(row)}:{seed:08x}:{ROW_LOW}:{ROW_HIGH}\tfnv:{fingerprint(result):016x}")
    tokens = views[TOKENS_TABLE]
    for label, row in written_rows(tokens, require):
        result = block_mirror.product(tokens, row)
        block_exact.note(measured, "product", block_exact.check_product(label, tokens, row, result))
        out.append(f"written\t{label}\t{TOKENS_TABLE}\t{field(row)}\t{field(result)}")
    return out


def text_lines(views, figures, blocks, power, slower, measured):
    """Three tokens through every block, each seeing those before it; two more in front
    of the first block; then the scores of each of the three and of a row of the table,
    and the length of the working row for each count of visible tokens."""
    (rows, cols), weights = tokens = views[TOKENS_TABLE]
    text = [rows - 1, 0, rows // 2]
    out = [f"text\ttokens={','.join(map(str, text))}\tpositions={','.join(map(str, POSITIONS))}"]
    of_block = [{short: views[f"blk.{block}.{short}.weight"] for short in IN_A_BLOCK} for block in range(blocks)]
    seen, scored = [([], []) for _ in of_block], []

    def step_of(own, position, state, keys, values):
        found = block_mirror.step(own, figures, position, state, keys, values)
        keep(measured, block_exact.check_step(own, figures, power, slower, position, state, keys, values, found))
        return found

    def scores_of(state):
        normalized, result = block_mirror.scores(tokens, views[OUTPUT_GAINS], figures.epsilon, state)
        keep(measured, block_exact.check_scores(tokens, views[OUTPUT_GAINS], figures.epsilon, state, normalized, result))
        return field(result)

    # The row of token 0, straight from the table: it is small, so the epsilon of the
    # output normalization weighs. The states after the blocks are too large to show it.
    direct = f"direct\ttoken=0\t{scores_of(weights[:cols])}"
    for token, position in zip(text, POSITIONS):
        # The row of the token: the script of the weights decoded and checked every row.
        state = weights[token * cols:(token + 1) * cols]
        for block, own in enumerate(of_block):
            keys, values = seen[block]
            found = step_of(own, position, state, keys, values)
            seen[block] = (keys + found.key_turned, values + found.value)
            visible = len(seen[block][0]) // len(found.key_turned)
            out.append(f"step\tblock={block}\ttoken={token}\tposition={position}\tvisible={visible}" + prints(found))
            state = found.state
        scored.append(f"scores\ttoken={token}\tposition={position}\t{scores_of(state)}")
    # The second token again in front of block 0, seeing no token: a state that its step
    # must not have, or it saw nothing of the first token there.
    token, position = text[1], POSITIONS[1]
    found = step_of(of_block[0], position, weights[token * cols:(token + 1) * cols], [], [])
    out.append(f"alone\tblock=0\ttoken={token}\tposition={position}\tvisible=1\tstate=fnv:{fingerprint(found.state):016x}")
    keys, values = seen[0]
    for name, position in EDGES:
        state = [0.0] * cols if name == "zeros" else weights[cols:2 * cols]
        found = step_of(of_block[0], position, state, keys, values)
        out.append(f"edge\t{name}\tblock=0\tposition={position}\tvisible={len(text) + 1}" + prints(found))
    working = [f"working\tvisible={count}\tvalues={block_mirror.working_len(figures, count)}"
               for count in range(1, len(text) + 1)]
    return out + scored + [direct] + working


def distinct(out):
    """No two results of the record hold the same values. This refuses a second token
    that saw nothing of the first in block 0: its state would be the one of the `alone`
    line. It shows nothing else of what a token saw, nor that each block changed its
    state: the committed record, which the engine builds too, holds those."""
    prints = [part.split("fnv:")[1] for line in out[1:] for part in line.split("\t") if "fnv:" in part]
    require(len(set(prints)) == len(prints), "two results hold the same values")


def lines(manifest=MANIFEST):
    """The lines of the record, and the largest distances to exact arithmetic."""
    record, _, _, data, held = model_weights.small_model(manifest)
    figures, blocks, power, slower = figures_of(record)
    views = {name: values if shape is None else (shape, values) for name, shape, values, _ in held}
    measured = {}
    out = [f"file\tbytes={len(data)}\tfnv:{fnv1a64(data):016x}"]
    try:
        out += product_lines(views, measured)
        out += text_lines(views, figures, blocks, power, slower, measured)
    except Refused as refusal:
        require(False, f"a step of the small model is refused: {refusal}")
    distinct(out)
    return out, measured


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    # Read before computing: a file that cannot be a record is refused at once.
    recorded = read_lines(arguments.check) if arguments.check else None
    fresh, measured = lines()
    largest = ", ".join(f"{name} {float(distance):.3f}" for name, distance in sorted(measured.items()))
    if arguments.write:
        arguments.write.write_text("\n".join(HEADER + fresh) + "\n", encoding="utf-8")
        print(f"Block of the small model written: {len(fresh)} lines. Largest distances: {largest}.")
    else:
        found = model_weights.problem(fresh, recorded)
        require(found is None, f"{arguments.check}: {found}")
        print(f"Block of the small model reproduced: {len(fresh)} lines identical. Largest distances: {largest}.")


if __name__ == "__main__":
    main()
