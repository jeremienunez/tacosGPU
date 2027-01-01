"""Cases of the recurrence that the engine must reproduce, computed in 64 bits.

`rates`: the write weight and the decay of a head for gates that are null, very
negative and very positive. `width`: a memory and a write too small to change the same
value kept as a binary16. `long`: the memory of one head over as many tokens as the
longest context that the campaign of the bench proposes, with what the tokens read at
chosen places. The inputs of `long` are drawn in 32 bits from a seed, so the engine
draws the same ones. fixtures/hybrid/README.md describes the lines.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import json
import math
import struct
from pathlib import Path

from hybrid_compare import Refused
from hybrid_math import exp, sigmoid, softplus
from hybrid_small import settings
from operator_float32 import uniform

CAMPAIGN = Path(__file__).resolve().parents[1] / "research" / "hybrid" / "bench" / "campaign.json"
LARGEST, SIGN = 0x7F7FFFFF, 0x80000000
# Gates where neither end is reached, then on both sides of the threshold past which the
# reference adds the gate itself.
GATES = [0.0, 1e-30, 1.0, 5.0, 19.5, 20.0, 20.5, 100.0, 1e4, 1e30]
RATES = [(0.0, -1.5), (0.0, -0.0625), (1.0, -1.5), (-1.0, -0.75), (0.0, -0.0), (0.0, -1e-30)]
# The model whose head the long case borrows, its seed, and the bounds of what is drawn.
BORROWED, SEED, STEP = "a", 0x51A7E5ED, 0x9E3779B9
DRAWN = (("query", -1.0, 1.0), ("key", -1.0, 1.0), ("value", -1.0, 1.0), ("forget", 0.5, 1.0), ("write", 0.0, 1.0))
# The memory of the case `width`: one head of four values, a cell of one, a write of 2^-20.
SMALL, CELL, WRITE = 4, 5, 2.0 ** -20


def bits(value):
    return struct.unpack(">I", struct.pack(">f", value))[0]


def single(word):
    return struct.unpack(">f", struct.pack(">I", word))[0]


def words(values):
    return "".join(f"{bits(value):08x}" for value in values)


def advance(memory, query, key, value, forget, write, size):
    """One token through the memory of one head, as hybrid_reference.py writes it: the
    memory by key then value, the query and the key already of length one."""
    kept = [[forget * x for x in cells] for cells in memory]
    found = [math.fsum(kept[i][j] * key[i] for i in range(size)) for j in range(size)]
    error = [write * (value[j] - found[j]) for j in range(size)]
    memory = [[kept[i][j] + key[i] * error[j] for j in range(size)] for i in range(size)]
    read = [math.fsum(memory[i][j] * query[i] for i in range(size)) / math.sqrt(size) for j in range(size)]
    return memory, read


def unit(x, eps):
    norm = max(math.sqrt(math.fsum(value * value for value in x)), eps)
    return [value / norm for value in x]


def rates():
    out = []
    gates = [single(word) for gate in GATES for word in sorted({bits(gate), bits(gate) | SIGN})]
    gates += [single(LARGEST), single(LARGEST | SIGN)]
    for gate in gates:
        out.append(f"write\t{bits(gate):08x}\t{bits(sigmoid(gate)):08x}")
        for bias, rate in RATES:
            bias, rate = single(bits(bias)), single(bits(rate))
            decay = exp(rate * softplus(gate + bias))
            out.append(f"forget\t{bits(gate):08x}\t{bits(bias):08x}\t{bits(rate):08x}\t{bits(decay):08x}")
    return out


def width():
    """A cell of one and a write of 2^-20: the binary16 nearest to the new cell is still one."""
    key = [1.0 if at == CELL // SMALL else 0.0 for at in range(SMALL)]
    value = [1.0 + WRITE if at == CELL % SMALL else 0.0 for at in range(SMALL)]
    memory = [[1.0 if SMALL * i + j == CELL else 0.0 for j in range(SMALL)] for i in range(SMALL)]
    after, _ = advance(memory, key, key, value, 1.0, 1.0, SMALL)
    before, new = memory[CELL // SMALL][CELL % SMALL], after[CELL // SMALL][CELL % SMALL]
    half = lambda x: struct.unpack("<e", struct.pack("<e", x))[0]
    if not (half(new) == half(before) and bits(new) != bits(before)):
        raise Refused("width: the write changes the binary16 cell, or does not change the 32-bit one")
    flat = lambda rows: words(x for cells in rows for x in cells)
    return [f"width\t{SMALL}\t{CELL}\t{flat(memory)}\t{words(key)}\t{words(value)}\t{flat(after)}"]


def longest():
    """The longest context of the points of the campaign where a text is generated. Those that
    load a context came later, and this record keeps its length."""
    points = json.loads(CAMPAIGN.read_text(encoding="utf-8"))["points"].values()
    return max(point["context"] for point in points if not point.get("load"))


def long():
    s = settings()[BORROWED]
    size, eps, length = s["state"], single(int(s["epsilon"], 16)), longest()
    drawn = {name: uniform(length * (size if at < 3 else 1), (SEED + STEP * at) & 0xFFFFFFFF, low, high)
             for at, (name, low, high) in enumerate(DRAWN)}
    memory, out = [[0.0] * size for _ in range(size)], []
    places = sorted({length} | {2 ** power for power in range(length.bit_length()) if 2 ** power <= length})
    for token in range(length):
        row = lambda name: drawn[name][size * token:size * token + size]
        memory, read = advance(memory, unit(row("query"), eps), unit(row("key"), eps), row("value"),
                               drawn["forget"][token], drawn["write"][token], size)
        if token + 1 in places:
            out.append(f"read\t{token + 1}\t{words(read)}")
    bounds = "\t".join(f"{name}={bits(low):08x},{bits(high):08x}" for name, low, high in DRAWN)
    head = f"long\tsize={size}\tepsilon={bits(eps):08x}\ttokens={length}\tseed={SEED:08x}\tstep={STEP:08x}\t{bounds}"
    return [head] + out + [f"memory\t{length}\t{words(x for cells in memory for x in cells)}"]


def lines():
    """The lines of recurrence_cases.tsv."""
    return ["# Cases of the recurrence, computed in 64 bits by the hybrid reference.",
            "# Written by scripts/hybrid_records.py: do not edit by hand.",
            "# The lines and their fields are described in fixtures/hybrid/README.md."] + rates() + width() + long()
