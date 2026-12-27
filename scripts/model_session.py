#!/usr/bin/env python3
"""Write, or check, what the tokens of a text give through every block of the small model.

The file of the small model is the one of model_weights.py. This script takes the tokens
of two texts through the two blocks, one token after the other: a token is at the
position of its place in its text, and in each block it sees the tokens of its text that
came before it. Then it gives the output scores of each token. Nothing is computed in a
new way: each step is the mirror of a block, block_mirror.py, and goes through its exact
check, block_exact.py. What is written here is which rows go to which step. It also
counts the values that a cache of keys and values holds for a context. No Rust code is
used. The Rust tests S02 to S07 build the same file and compare. See docs/SESSION.md.

    model_session.py --write <file.tsv>
    model_session.py --check <file.tsv>

The manifest is the one of the small model: none is taken from the command line. Needs
Python 3.9 and nothing else.
"""
import argparse
import sys
from pathlib import Path

import block_exact
import block_mirror
import model_block
import model_weights
from model_memory import read_lines
from operator_float32 import fingerprint
from operator_mirror import Refused
from operator_oracle import field
from oracle_gguf import fnv1a64

HEADER = [
    "# What the tokens of two texts give through every block of the small model.",
    "# Written by scripts/model_session.py from small_manifest.tsv: do not edit by hand.",
    "# Lines and fields are described in fixtures/session/README.md.",
]
# The texts, each under its name: a token that comes twice in each, and no token in both.
TEXTS = (("a", (4, 0, 2, 0)), ("b", (1, 3, 1)))
# The contexts whose count is recorded: one token, three, and the trained context.
CONTEXTS = (1, 3, None)


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"model_session.py: {message}")


def counts_of(record):
    """The whole numbers that the record of the configuration states under `figures`."""
    pairs = (pair.split("=") for pair in model_weights.stated(record, "figures"))
    return {name: int(value) for name, value in pairs}


def cache_values(counts, context):
    """How many values a cache of keys and values holds for `context` tokens: for every
    block and every token, one key and one value per head of keys."""
    require(1 <= context <= counts["trained_context"],
            f"a context of {context} is not between 1 and {counts['trained_context']}")
    return 2 * counts["blocks"] * counts["kv_heads"] * counts["head"] * context


def cache_lines(counts):
    """The count of a cache for each context of CONTEXTS."""
    contexts = [counts["trained_context"] if context is None else context for context in CONTEXTS]
    return [f"cache\tcontext={context}\tvalues={cache_values(counts, context)}" for context in contexts]


def text_lines(name, text, views, figures, blocks, power, slower, measured):
    """The tokens of one text through every block, then the scores of each. A token is
    at the position of its place; in a block it sees the keys and the values that this
    block made for the tokens before it. Returns the lines, and the results of each step
    as (block, token, state, key, value)."""
    (rows, cols), weights = tokens = views[model_block.TOKENS_TABLE]
    gains = views[model_block.OUTPUT_GAINS]
    require(all(0 <= token < rows for token in text), f"text {name}: a token is not one of {rows}")
    of_block = [{short: views[f"blk.{block}.{short}.weight"] for short in model_block.IN_A_BLOCK}
                for block in range(blocks)]
    # What each block keeps of the tokens that it has seen: their keys, then their values.
    seen = [([], []) for _ in of_block]
    out, results = [f"text\tname={name}\ttokens={','.join(map(str, text))}"], []
    for place, token in enumerate(text):
        # The row of the token: the script of the weights decoded and checked every row.
        state = weights[token * cols:(token + 1) * cols]
        for block, own in enumerate(of_block):
            keys, values = seen[block]
            found = block_mirror.step(own, figures, place, state, keys, values)
            model_block.keep(measured, block_exact.check_step(
                own, figures, power, slower, place, state, keys, values, found))
            seen[block] = (keys + found.key_turned, values + found.value)
            results.append((block, token, found.state, found.key_turned, found.value))
            out.append(f"step\ttext={name}\tplace={place}\tblock={block}\ttoken={token}" + model_block.prints(found))
            state = found.state
        normalized, result = block_mirror.scores(tokens, gains, figures.epsilon, state)
        model_block.keep(measured, block_exact.check_scores(tokens, gains, figures.epsilon, state, normalized, result))
        out.append(f"scores\ttext={name}\tplace={place}\ttoken={token}\t{field(result)}")
    return out, results


def told_apart(results):
    """Every state is another row, and every key. A value is the row of another value
    only in the first block, for the same token: there a value depends neither on the
    place of its token nor on what the token sees. A record that says otherwise is not
    written: a step was given the rows of another."""
    states = [fingerprint(state) for _, _, state, _, _ in results]
    keys = [fingerprint(key) for _, _, _, key, _ in results]
    require(len(set(states)) == len(states), "two states hold the same values")
    require(len(set(keys)) == len(keys), "two keys hold the same values")
    values = [(block, token, fingerprint(value)) for block, token, _, _, value in results]
    for place, (block, token, value) in enumerate(values):
        for other_block, other_token, other in values[:place]:
            same = block == other_block == 0 and token == other_token
            require((value == other) == same,
                    f"the values of tokens {other_token} and {token} in blocks {other_block} and {block}: "
                    + ("not the same row" if same else "the same row"))


def lines(texts=TEXTS):
    """The lines of the record, and the largest distances to exact arithmetic."""
    record, _, _, data, held = model_weights.small_model(model_block.MANIFEST)
    figures, blocks, power, slower = model_block.figures_of(record)
    views = {name: values if shape is None else (shape, values) for name, shape, values, _ in held}
    measured, results = {}, []
    out = [f"file\tbytes={len(data)}\tfnv:{fnv1a64(data):016x}"] + cache_lines(counts_of(record))
    require(len({name for name, _ in texts}) == len(texts), "two texts have the same name")
    try:
        for name, text in texts:
            require(len(text) > 0, f"text {name}: no token")
            found, steps = text_lines(name, text, views, figures, blocks, power, slower, measured)
            out, results = out + found, results + steps
    except Refused as refusal:
        require(False, f"a step of the small model is refused: {refusal}")
    told_apart(results)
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
        print(f"Texts through the small model written: {len(fresh)} lines. Largest distances: {largest}.")
    else:
        found = model_weights.problem(fresh, recorded)
        require(found is None, f"{arguments.check}: {found}")
        print(f"Texts through the small model reproduced: {len(fresh)} lines identical. Largest distances: {largest}.")


if __name__ == "__main__":
    main()
