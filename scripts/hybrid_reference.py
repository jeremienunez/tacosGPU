"""The reference of the hybrid graph: a whole text at once, in 64-bit floats.

Every table is brought back to the plain basis, so a product is y = W x with no rotation
of x. The convolution of a recurrent block is taken over the whole text before its
memory moves; the attention sees the whole text under its causal rule. The definitions
are those of PrismML llama.cpp, commit cec1602 (qwen35.cpp, delta-net-base.cpp, ops.cpp):
docs/HYBRID.md gives each formula. hybrid_steps.py computes the same values another way.

An activation rule says what enters a product by a ternary table: `float`, the values
as they are, or `int8/<n>`, the rotated values rounded to 8 bits by groups of n.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import math
from operator import mul

from hybrid_math import exp, power, sigmoid, silu, sin_cos, softplus
from hybrid_ptq import rotate

LEVELS = 127
FLOAT, INT8 = "float", "int8"
PARTS = 3


class Rule:
    """An activation rule, and the closest that a value came to a rounding tie."""

    def __init__(self, label):
        name, _, group = label.partition("/")
        if (name, bool(group)) not in ((FLOAT, False), (INT8, True)):
            raise ValueError(f"{label}: an activation rule is float or int8/<group>")
        self.label, self.group, self.margin = label, int(group or 0), 0.5

    def levels(self, part):
        """The whole steps of one group, with their signs, and its step: peak / 127. Half
        a step goes to the even one; a null group has null steps and a null step."""
        peak, found = max(abs(value) for value in part), []
        for value in part:
            level = abs(value) * LEVELS / peak if peak else 0.0
            self.margin = min(self.margin, abs(level - math.floor(level) - 0.5))
            found.append(math.copysign(round(level), value))
        return found, peak / LEVELS

    def round(self, values):
        """Each group to whole steps of its peak / 127: what `levels` gives, as values."""
        out = []
        for start in range(0, len(values), self.group):
            found, step = self.levels(values[start:start + self.group])
            out += [level * step for level in found]
        return out

    def through(self, x, signs, block):
        """What a ternary product receives, in the plain basis."""
        if not self.group:
            return x
        if signs is None:
            return self.round(x)
        rounded = self.round(rotate([value * sign for value, sign in zip(x, signs)], block))
        return [value * sign for value, sign in zip(rotate(rounded, block), signs)]


def product(model, name, vectors, rule):
    table = model.plain(name)
    out = []
    for x in vectors:
        entered = model.enter(name, x)
        if model.ternary(name):
            entered = rule.through(entered, model.fold(name), model.block)
        out.append([math.fsum(map(mul, row, entered)) for row in table])
    return out


def rms(x, gains, eps):
    root = math.sqrt(math.fsum(value * value for value in x) / len(x) + eps)
    return [gain * value / root for gain, value in zip(gains, x)]


def unit(x, eps):
    norm = max(math.sqrt(math.fsum(value * value for value in x)), eps)
    return [value / norm for value in x]


def turn(model, x, position):
    """The first values of a head turned by pairs (j, j + half) with the position."""
    half, out, cycle = model.rot // 2, list(x), sum(model.sections)
    for j in range(half):
        k = j % cycle
        # A pair follows the position of its section, or the null position past that section.
        moves = k < PARTS * model.sections[k % PARTS]
        sine, cosine = sin_cos(position * power(model.theta, (-2 * j, model.rot)) if moves else 0.0)
        out[j] = x[j] * cosine - x[j + half] * sine
        out[j + half] = x[j] * sine + x[j + half] * cosine
    return out


def attention(model, block, a, rule, memory):
    d, heads, kv, name = model.head, model.heads, model.kv_heads, f"blk.{block}."
    both = product(model, name + "attn_q.weight", a, rule)
    keys = product(model, name + "attn_k.weight", a, rule)
    values = product(model, name + "attn_v.weight", a, rule)
    q_gains, k_gains = model.gains(name + "attn_q_norm.weight"), model.gains(name + "attn_k_norm.weight")
    count = range(len(a))
    q = [[turn(model, rms(both[t][2 * d * h:2 * d * h + d], q_gains, model.eps), t) for h in range(heads)]
         for t in count]
    k = [[turn(model, rms(keys[t][d * g:d * g + d], k_gains, model.eps), t) for g in range(kv)] for t in count]
    v = [[values[t][d * g:d * g + d] for g in range(kv)] for t in count]
    out = []
    for t in count:
        row = []
        for h in range(heads):
            g = h // (heads // kv)
            scores = [math.fsum(map(mul, q[t][h], k[u][g])) / math.sqrt(d) for u in range(t + 1)]
            weights = [exp(score - max(scores)) for score in scores]
            total = math.fsum(weights)
            seen = [math.fsum(weights[u] * v[u][g][i] for u in range(t + 1)) / total for i in range(d)]
            gate = both[t][2 * d * h + d:2 * d * h + 2 * d]
            row += [value * sigmoid(z) for value, z in zip(seen, gate)]
        out.append(row)
    memory[f"memory.{block}.keys"] = [x for row in k for head in row for x in head]
    memory[f"memory.{block}.values"] = [x for row in v for head in row for x in head]
    return product(model, name + "attn_output.weight", out, rule)


def recurrent(model, block, a, rule, memory):
    size, nk, nv, name = model.state, model.key_heads, model.value_heads, f"blk.{block}."
    mixed = product(model, name + "attn_qkv.weight", a, rule)
    gates = product(model, name + "attn_gate.weight", a, rule)
    taps, eps = model.matrix(name + "ssm_conv1d.weight"), model.eps
    write, forget = model.matrix(name + "ssm_beta.weight"), model.matrix(name + "ssm_alpha.weight")
    bias, rate, gains = (model.gains(name + end) for end in ("ssm_dt.bias", "ssm_a", "ssm_norm.weight"))
    past = model.kernel - 1
    line = [[0.0] * len(taps)] * past + mixed
    conv = [[silu(math.fsum(taps[c][i] * line[t + i][c] for i in range(model.kernel)))
             for c in range(len(taps))] for t in range(len(a))]
    memory[f"memory.{block}.convolution"] = [x for row in line[len(a):] for x in row]
    state = [[[0.0] * size for _ in range(size)] for _ in range(nv)]
    out = []
    for t, c in enumerate(conv):
        q = [unit(c[size * h:size * h + size], eps) for h in range(nk)]
        k = [unit(c[size * (nk + h):size * (nk + h) + size], eps) for h in range(nk)]
        row = []
        for h in range(nv):
            v = c[size * (2 * nk + h):size * (2 * nk + h) + size]
            beta = sigmoid(math.fsum(map(mul, write[h], a[t])))
            decay = exp(rate[h] * softplus(math.fsum(map(mul, forget[h], a[t])) + bias[h]))
            key, query = k[h % nk], q[h % nk]
            kept = [[decay * x for x in cells] for cells in state[h]]
            found = [math.fsum(kept[i][j] * key[i] for i in range(size)) for j in range(size)]
            error = [beta * (v[j] - found[j]) for j in range(size)]
            state[h] = [[kept[i][j] + key[i] * error[j] for j in range(size)] for i in range(size)]
            read = [math.fsum(state[h][i][j] * query[i] for i in range(size)) / math.sqrt(size)
                    for j in range(size)]
            gate = gates[t][size * h:size * h + size]
            row += [value * silu(z) for value, z in zip(rms(read, gains, eps), gate)]
        out.append(row)
    memory[f"memory.{block}.recurrence"] = [x for head in state for cells in head for x in cells]
    return product(model, name + "ssm_out.weight", out, rule)


def forward(model, ids, rule):
    """Every state of a text, by name: the lookup, each block, the last normalization, the
    scores, then the memory of each block after the last token."""
    states, memory = {}, {}
    x = [model.plain("token_embd.weight")[token] for token in ids]
    states["lookup"] = x
    for block in range(model.layers):
        name = f"blk.{block}."
        a = [rms(row, model.gains(name + "attn_norm.weight"), model.eps) for row in x]
        mixer = recurrent if model.recurrent(block) else attention
        h = [[p + q for p, q in zip(*pair)] for pair in zip(mixer(model, block, a, rule, memory), x)]
        f = [rms(row, model.gains(name + "post_attention_norm.weight"), model.eps) for row in h]
        gate = product(model, name + "ffn_gate.weight", f, rule)
        up = product(model, name + "ffn_up.weight", f, rule)
        inner = [[silu(g) * u for g, u in zip(*pair)] for pair in zip(gate, up)]
        down = product(model, name + "ffn_down.weight", inner, rule)
        x = [[p + q for p, q in zip(*pair)] for pair in zip(down, h)]
        states[f"block.{block}"] = x
    last = [rms(row, model.gains("output_norm.weight"), model.eps) for row in x]
    states["last"] = last
    states["scores"] = product(model, model.output, last, rule)
    flat = {name: [value for row in rows for value in row] for name, rows in states.items()}
    return {**flat, **memory}
