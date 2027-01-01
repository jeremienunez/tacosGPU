"""Texts through the small models with their keys and values in 16 bits.

The dense model goes through block_mirror.py, whose 32-bit arithmetic gives the words of the
engine; a hybrid one through hybrid_steps.py, in 64-bit floats, which the engine follows within
a bound. Each token reads its own key and value as the cache gives them back. No Rust code.
"""
import struct

import attention_mirror
import block_mirror
import hybrid_small
import model_block
import model_session
import model_weights
from hybrid_model import Model
from hybrid_steps import Session
from kv_sixteen_bits import opened, rounded
from operator_oracle import field

GENERATED = 3
# A model, and a text whose next token is not the same once its cache has 16 bits. A search of
# 2,532 tokens found none for model `a`, where one block in four keeps keys and values.
PARTED = "b", [76]


def stored(row):
    return [opened(rounded(value)) for value in row]


def first_choice(scores):
    return scores.index(max(scores))


def continued(text, through):
    """Take a text through a model, then the tokens that it chooses: those tokens."""
    chosen = [first_choice([through(token) for token in text][-1])]
    while len(chosen) < GENERATED:
        chosen.append(first_choice(through(chosen[-1])))
    return ",".join(map(str, chosen))


def dense_text(name, text, views, figures, blocks):
    (_, cols), weights = tokens = views[model_block.TOKENS_TABLE]
    of_block = [{short: views[f"blk.{block}.{short}.weight"] for short in model_block.IN_A_BLOCK}
                for block in range(blocks)]
    seen, out, places = [([], []) for _ in of_block], [], iter(range(len(text) + GENERATED))

    def through(token):
        place, state = next(places), weights[token * cols:(token + 1) * cols]
        for block, own in enumerate(of_block):
            keys, values = seen[block]

            def attend(queries, key, value):
                seen[block] = keys + stored(key), values + stored(value)
                return attention_mirror.attend(figures.heads, queries, *seen[block])

            found = block_mirror.step(own, figures, place, state, keys, values, attend)
            found = found._replace(key_turned=stored(found.key_turned), value=stored(found.value))
            out.append(f"step\ttext={name}\tplace={place}\tblock={block}\ttoken={token}" + model_block.prints(found))
            state = found.state
        _, scores = block_mirror.scores(tokens, views[model_block.OUTPUT_GAINS], figures.epsilon, state)
        out.append(f"scores\ttext={name}\tplace={place}\ttoken={token}\t{field(scores)}")
        return scores

    chosen = continued(text, through)
    listed = ",".join(map(str, text))
    return [f"text\tname={name}\ttokens={listed},{chosen.rpartition(',')[0]}", *out,
            f"generated\ttext={name}\tafter={len(text)}\ttokens={chosen}"]


def dense():
    record, _, _, _, held = model_weights.small_model(model_block.MANIFEST)
    figures, blocks, _, _ = model_block.figures_of(record)
    views = {name: values if shape is None else (shape, values) for name, shape, values, _ in held}
    for name, text in model_session.TEXTS:
        yield from dense_text(name, text, views, figures, blocks)


class SixteenBits(Session):
    """A session that keeps its keys and values in 16 bits, and what they were before."""

    def __init__(self, model):
        super().__init__(model, "float")
        self.exact = []

    def stored(self, row):
        self.exact += row
        return stored(row)


def hybrid():
    word = lambda value: struct.pack(">f", value).hex()
    for name, settings in hybrid_small.settings().items():
        session = SixteenBits(Model(hybrid_small.build(settings, name)))
        text = [int(token) for token in settings["text"].split(",")]
        chosen = continued(text, session.step)
        yield f"text\t{name}\t{settings['text']}\t{chosen}"
        # The keys of every head of a token, then its values, block after block.
        rows = {"kept": session.exact, "scores": session.trace["scores"],
                "last": session.trace["last"]}
        for state, values in rows.items():
            yield f"state\t{name}\t{state}\t{len(values)}\t{''.join(map(word, values))}"
        if name == PARTED[0]:
            pair = Session(session.model, "float"), SixteenBits(session.model)
            exact, half = ([first_choice(one.step(token)) for token in PARTED[1]][-1] for one in pair)
            assert exact != half
            yield f"parted\t{name}\t{','.join(map(str, PARTED[1]))}\t{exact}\t{half}"
