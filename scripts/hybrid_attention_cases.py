"""A case of the attention that the engine must reproduce, computed in 64 bits.

`last`: one token at the last place of the longest context that the campaign of the
bench proposes, with a cache that lacks only that place. The record holds the table of
its angles, its queries and its keys once normalized and turned, and what its heads give
after their gate. Every input is drawn in 32 bits from a seed, so the engine draws the
same ones: the rows of the token, the gains, then the keys and the values of the cache
as a session would have stored them. fixtures/hybrid/README.md describes the lines.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import math
from operator import mul
from types import SimpleNamespace

from hybrid_math import exp, sigmoid
from hybrid_recurrence_cases import bits, longest, single, words
from hybrid_reference import rms, turn
from hybrid_small import settings
from operator_float32 import uniform

# The model whose figures the case borrows, its seed, and the bounds of what is drawn.
BORROWED, SEED, STEP = "a", 0xA77E4D05, 0x9E3779B9
DRAWN = (("queries", -1.0, 1.0), ("gates", -4.0, 4.0), ("key", -1.0, 1.0), ("value", -1.0, 1.0),
         ("query_gain", 0.5, 1.5), ("key_gain", 0.5, 1.5), ("keys", -2.0, 2.0), ("values", -1.0, 1.0))


def lines():
    """The lines of attention_cases.tsv."""
    s = settings()[BORROWED]
    heads, kv, d, tokens = s["heads"], s["kv_heads"], s["head_length"], longest()
    eps, place = single(int(s["epsilon"], 16)), tokens - 1
    sections = [int(count) for count in str(s["sections"]).split(",")]
    model = SimpleNamespace(rot=s["rotary"], sections=sections, theta=single(int(s["frequency_base"], 16)))
    counts = (heads * d, heads * d, kv * d, kv * d, d, d, place * kv * d, place * kv * d)
    drawn = {name: uniform(count, (SEED + STEP * at) & 0xFFFFFFFF, low, high)
             for at, ((name, low, high), count) in enumerate(zip(DRAWN, counts))}
    head = lambda row, at: row[d * at:d * at + d]
    key = [turn(model, rms(head(drawn["key"], g), drawn["key_gain"], eps), place) for g in range(kv)]
    stored = lambda name, last: [[head(drawn[name], kv * token + g) for g in range(kv)]
                                 for token in range(place)] + [last]
    keys, values = stored("keys", key), stored("values", [head(drawn["value"], g) for g in range(kv)])
    queries, out = [], []
    for h in range(heads):
        g = h * kv // heads
        query = turn(model, rms(head(drawn["queries"], h), drawn["query_gain"], eps), place)
        scores = [math.fsum(map(mul, query, past[g])) / math.sqrt(d) for past in keys]
        weights = [exp(score - max(scores)) for score in scores]
        for i in range(d):
            seen = math.fsum(w * past[g][i] for w, past in zip(weights, values)) / math.fsum(weights)
            out.append(seen * sigmoid(drawn["gates"][d * h + i]))
        queries += query
    # The table of the place: a cosine then a sine for each pair, as one pair of ones turns.
    angle = [x for j in range(model.rot // 2)
             for x in turn(model, [float(at == j) for at in range(model.rot)], place)[j::model.rot // 2]]
    bounds = "\t".join(f"{name}={bits(low):08x},{bits(high):08x}" for name, low, high in DRAWN)
    figures = (f"heads={heads}\tkv_heads={kv}\thead={d}\trotary={model.rot}\t"
               f"sections={','.join(map(str, model.sections))}\tbase={bits(model.theta):08x}\t"
               f"epsilon={bits(eps):08x}\ttokens={tokens}\tseed={SEED:08x}\tstep={STEP:08x}")
    part = lambda name, row: f"{name}\t{len(row)}\t{words(row)}"
    return ["# A case of the attention, computed in 64 bits by the hybrid reference.",
            "# Written by scripts/hybrid_records.py: do not edit by hand.",
            "# The lines and their fields are described in fixtures/hybrid/README.md.",
            f"last\t{figures}\t{bounds}", part("angle", angle), part("query", queries),
            part("key", [x for row in key for x in row]), part("output", out)]
