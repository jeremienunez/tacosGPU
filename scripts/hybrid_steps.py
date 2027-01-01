"""The hybrid graph a second way: one token at a time, on the tables as the file stores them.

hybrid_reference.py brings every table back to the plain basis and takes a whole text at
once. Here nothing is brought back: the input of a product is given its signs and
multiplied by the Walsh-Hadamard matrix written entry by entry, the convolution keeps
its last inputs, a recurrent head keeps its memory with the value first, the attention
keeps its keys. Sums are plain sums and the functions are those of the C library. The
two writings must agree to the tolerance `two_writings`: see docs/HYBRID.md. With `parts`
set to a dictionary, a session also keeps what happens inside its blocks, and which
roundings come within `near` of a tie: hybrid_parts.py writes them.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import math
from operator import mul

from hybrid_ptq import entry

LEVELS, LINEAR, PARTS, HALF = 127, 20.0, 3, 0.5
LOOKUP = "token_embd.weight"


def logistic(x):
    return 1.0 / (1.0 + math.exp(-x))


class Session:
    def __init__(self, model, label):
        self.model, self.group = model, int(label.partition("/")[2] or 0)
        size = model.block
        self.matrix = [[entry(r, c, size) for c in range(size)] for r in range(size)]
        self.position, self.trace, self.parts, self.near = 0, {}, None, 0.0
        self.line, self.cells, self.keys, self.values, self.ties = {}, {}, {}, {}, {}

    def spin(self, x):
        size, out = self.model.block, []
        for start in range(0, len(x), size):
            group = x[start:start + size]
            out += [sum(map(mul, row, group)) for row in self.matrix]
        return out

    def keep(self, name, values):
        if self.parts is not None:
            self.parts.setdefault(name, []).extend(values)

    def pack(self, x, close):
        """8-bit levels by groups: whole steps of the peak of the group over 127. `close`
        receives the place and the signed level of each one that comes within `near` of a tie."""
        out = []
        for start in range(0, len(x), self.group):
            part = x[start:start + self.group]
            peak = max(map(abs, part))
            exact = [abs(value) * LEVELS / peak if peak else 0.0 for value in part]
            close += [(start + at, int(math.copysign(round(level), part[at])))
                      for at, level in enumerate(exact) if abs(level % 1 - HALF) < self.near]
            out += [math.copysign(round(level) * peak / LEVELS, value) for level, value in zip(exact, part)]
        return out

    def product(self, name, x):
        model = self.model
        x, signs = model.enter(name, x), model.fold(name)
        if signs is not None:
            x = self.spin([value * sign for value, sign in zip(x, signs)])
        close, base = [], len((self.parts or {}).get("into." + name, ()))
        if self.group and model.ternary(name):
            x = self.pack(x, close)
            self.ties.setdefault(name, []).extend((self.position * len(x) + at, level) for at, level in close)
        self.keep("ties." + name, [base + at for at, _ in close])
        self.keep("into." + name, x)
        return [sum(map(mul, row, x)) for row in model.stored(name)]

    def norm(self, x, name):
        root = math.sqrt(sum(value * value for value in x) / len(x) + self.model.eps)
        return [gain * value / root for gain, value in zip(self.model.gains(name), x)]

    def turn(self, x):
        model, out = self.model, list(x)
        half, cycle = model.rot // 2, sum(model.sections)
        for j in range(half):
            k = j % cycle
            place = self.position if k < PARTS * model.sections[k % PARTS] else 0
            angle = place * model.theta ** (-2 * j / model.rot)
            out[j] = x[j] * math.cos(angle) - x[j + half] * math.sin(angle)
            out[j + half] = x[j] * math.sin(angle) + x[j + half] * math.cos(angle)
        return out

    def stored(self, row):
        """A key or a value of one head, as the cache gives it back."""
        return row

    def attention(self, block, a):
        model, name = self.model, f"blk.{block}."
        d, heads, kv = model.head, model.heads, model.kv_heads
        both = self.product(name + "attn_q.weight", a)
        keys = self.product(name + "attn_k.weight", a)
        values = self.product(name + "attn_v.weight", a)
        self.keys.setdefault(block, []).append(
            [self.stored(self.turn(self.norm(keys[d * g:d * g + d], name + "attn_k_norm.weight"))) for g in range(kv)])
        self.values.setdefault(block, []).append([self.stored(values[d * g:d * g + d]) for g in range(kv)])
        out = []
        for h in range(heads):
            g = h * kv // heads
            query = self.turn(self.norm(both[2 * d * h:2 * d * h + d], name + "attn_q_norm.weight"))
            weights = [math.exp(sum(map(mul, query, past[g])) / math.sqrt(d)) for past in self.keys[block]]
            for i in range(d):
                seen = sum(w * past[g][i] for w, past in zip(weights, self.values[block])) / sum(weights)
                out.append(seen * logistic(both[2 * d * h + d + i]))
        self.keep(f"gated.{block}", out)
        return self.product(name + "attn_output.weight", out)

    def memory(self, block, a):
        model, name = self.model, f"blk.{block}."
        size, nk, nv, eps = model.state, model.key_heads, model.value_heads, model.eps
        mixed = self.product(name + "attn_qkv.weight", a)
        gates = self.product(name + "attn_gate.weight", a)
        taps = model.matrix(name + "ssm_conv1d.weight")
        window = self.line.get(block, [[0.0] * len(mixed)] * (model.kernel - 1)) + [mixed]
        self.line[block] = window[1:]
        sums = [sum(taps[c][i] * window[i][c] for i in range(model.kernel)) for c in range(len(mixed))]
        conv = [value * logistic(value) for value in sums]
        self.keep(f"mixed.{block}", mixed)
        self.keep(f"conv.{block}", conv)
        write, forget = model.matrix(name + "ssm_beta.weight"), model.matrix(name + "ssm_alpha.weight")
        bias, rate = model.gains(name + "ssm_dt.bias"), model.gains(name + "ssm_a")
        cells = self.cells.setdefault(block, [[[0.0] * size for _ in range(size)] for _ in range(nv)])
        out = []
        for head in range(nv):
            shared = head % nk
            q = conv[size * shared:size * shared + size]
            k = conv[size * (nk + shared):size * (nk + shared) + size]
            v = conv[size * (2 * nk + head):size * (2 * nk + head) + size]
            q_norm = max(math.sqrt(sum(x * x for x in q)), eps)
            k_norm = max(math.sqrt(sum(x * x for x in k)), eps)
            beta = logistic(sum(map(mul, write[head], a)))
            rise = sum(map(mul, forget[head], a)) + bias[head]
            decay = math.exp(rate[head] * (rise if rise > LINEAR else math.log1p(math.exp(rise))))
            read = []
            for j, column in enumerate(cells[head]):
                for i in range(size):
                    column[i] *= decay
                found = sum(column[i] * k[i] / k_norm for i in range(size))
                error = beta * (v[j] - found)
                for i in range(size):
                    column[i] += k[i] / k_norm * error
                read.append(sum(column[i] * q[i] / q_norm for i in range(size)) / math.sqrt(size))
            self.keep(f"write.{block}", [beta])
            self.keep(f"forget.{block}", [decay])
            self.keep(f"cells.{block}.{head}", [column[i] for i in range(size) for column in cells[head]])
            self.keep(f"read.{block}", read)
            normed = self.norm(read, name + "ssm_norm.weight")
            gate = gates[size * head:size * head + size]
            out += [value * z * logistic(z) for value, z in zip(normed, gate)]
        self.keep(f"gated.{block}", out)
        return self.product(name + "ssm_out.weight", out)

    def note(self, name, values):
        self.trace.setdefault(name, []).extend(values)

    def step(self, token):
        """One token through every block: its output scores."""
        model = self.model
        x = model.stored(LOOKUP)[token]
        if LOOKUP in model.inverse:
            x = [value * sign for value, sign in zip(self.spin(x), model.signs_of(model.width))]
        self.note("lookup", x)
        for block in range(model.layers):
            name = f"blk.{block}."
            a = self.norm(x, name + "attn_norm.weight")
            mixer = self.memory if model.recurrent(block) else self.attention
            mixed = mixer(block, a)
            self.keep(f"mixer.{block}", mixed)
            h = [p + q for p, q in zip(x, mixed)]
            f = self.norm(h, name + "post_attention_norm.weight")
            gate, up = self.product(name + "ffn_gate.weight", f), self.product(name + "ffn_up.weight", f)
            inner = [g * logistic(g) * u for g, u in zip(gate, up)]
            x = [p + q for p, q in zip(h, self.product(name + "ffn_down.weight", inner))]
            self.note(f"block.{block}", x)
        last = self.norm(x, "output_norm.weight")
        self.note("last", last)
        scores = self.product(model.output, last)
        self.note("scores", scores)
        self.position += 1
        return scores

    def states(self):
        """Every state so far, under the names and in the order of the reference."""
        found = {name: list(values) for name, values in self.trace.items()}
        for block in range(self.model.layers):
            name = f"memory.{block}."
            if block in self.line:
                found[name + "convolution"] = [x for row in self.line[block] for x in row]
                size = range(self.model.state)
                found[name + "recurrence"] = [head[j][i] for head in self.cells[block] for i in size for j in size]
            else:
                found[name + "keys"] = [x for row in self.keys[block] for head in row for x in head]
                found[name + "values"] = [x for row in self.values[block] for head in row for x in head]
        return found
