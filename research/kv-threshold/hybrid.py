"""The hybrid models on the graphics card: a whole text at once, under several conditions.

The graph is the one of docs/HYBRID.md. Three blocks out of four carry a memory of fixed
size, which no condition changes; the fourth is an attention block, and only its keys and
its values are a cache. A table is used as the file holds it: the input is turned first.
"""
import cupy as cp
import numpy as np

from dense import activated, rms
from reading import mixed
from recurrence import carried

LOOKUP, OUTPUT = "token_embd.weight", "output.weight"
# Rows of a product held at once, and rows of the table of the output scores.
ROWS = 1 << 13


def silu(x):
    return x / (1 + cp.exp(-cp.clip(x, -80, 80)))


def sigmoid(x):
    return 1 / (1 + cp.exp(-cp.clip(x, -80, 80)))


def unit(x, tiny):
    return x / cp.maximum(cp.sqrt((x * x).sum(-1, keepdims=True)), tiny)


def walsh(size):
    """The normalized Walsh-Hadamard matrix: symmetric, and its own inverse."""
    matrix = np.ones((1, 1), "f")
    while len(matrix) < size:
        matrix = np.block([[matrix, matrix], [matrix, -matrix]])
    return cp.asarray(matrix / np.float32(size ** 0.5))


class Hybrid:
    def __init__(self, weights):
        self.weights, keys = weights, weights.keys
        key, turn = lambda name: keys["qwen35." + name], lambda name: keys["prism.hadamard." + name]
        self.layers, self.interval = key("block_count"), key("full_attention_interval")
        self.heads, self.shared = key("attention.head_count"), key("attention.head_count_kv")
        self.size, self.turning = key("attention.key_length"), key("rope.dimension_count")
        self.base, self.tiny = key("rope.freq_base"), key("attention.layer_norm_rms_epsilon")
        self.groups, self.values = key("ssm.group_count"), key("ssm.time_step_rank")
        self.taps, self.state = key("ssm.conv_kernel"), key("ssm.state_size")
        self.vocabulary = weights.tensors[LOOKUP][1][1]
        self.walsh, self.signs, at = walsh(turn("block_size")), {}, 0
        signs = np.asarray(turn("sign_values"), "f")
        for width in turn("sign_widths"):
            self.signs[width], at = cp.asarray(signs[at:at + width]), at + width
        self.turned, self.tied = set(turn("weight_names")), turn("tied_output") if OUTPUT not in weights.tensors else False
        self.grouped = bool(keys.get("prism.hadamard.gdn_v_grouped", False))
        # Where each value head of the graph sits in the columns of `ssm_out`.
        copies = self.values // self.groups
        order = [head + self.groups * copy for head in range(self.groups) for copy in range(copies)]
        self.order = cp.asarray(order if self.grouped else range(self.values))

    def turn(self, x):
        size = len(self.walsh)
        return (x.reshape(-1, size) @ self.walsh).reshape(x.shape)

    def entered(self, name, x, group):
        """What a table receives: the signs, the turn, then the 8-bit rounding when asked."""
        if name in self.turned or (name == LOOKUP and self.tied):
            x = self.turn(x * self.signs[x.shape[-1]])
        return activated(x, group)

    def product(self, name, x, condition):
        return self.entered(name, x, condition.activation) @ self.tables[name].T

    def head(self, x, count):
        return x.reshape(*x.shape[:-1], count, -1).swapaxes(-2, -3)

    def placed(self, x):
        """The first values of a head turned by the position."""
        half = self.turning // 2
        angle = cp.arange(x.shape[-2], dtype="d")[:, None] * self.base ** (-cp.arange(half, dtype="d") * 2 / self.turning)
        cosine, sine = cp.cos(angle).astype("f"), cp.sin(angle).astype("f")
        low, high, rest = x[..., :half], x[..., half:2 * half], x[..., 2 * half:]
        return cp.concatenate([low * cosine - high * sine, low * sine + high * cosine, rest], axis=-1)

    def attention(self, name, a, condition):
        gains = lambda end: self.weights.gains(name + end)
        both = self.head(self.product(name + "attn_q.weight", a, condition), self.heads)
        q, gate = both[..., :self.size], both[..., self.size:]
        k = self.head(self.product(name + "attn_k.weight", a, condition), self.shared)
        v = self.head(self.product(name + "attn_v.weight", a, condition), self.shared)
        q = self.placed(rms(q, gains("attn_q_norm.weight"), self.tiny))
        k = self.placed(rms(k, gains("attn_k_norm.weight"), self.tiny))
        y = mixed(q, k, v, condition.keys, condition.values, condition.page) * sigmoid(gate)
        return self.product(name + "attn_output.weight", y.swapaxes(-2, -3).reshape(*a.shape[:-1], -1), condition)

    def recurrent(self, name, a, condition):
        gains, (texts, count, _) = lambda end: self.weights.gains(name + end), a.shape
        line = self.product(name + "attn_qkv.weight", a, condition)
        taps, late = gains("ssm_conv1d.weight"), self.taps - 1
        line = cp.concatenate([cp.zeros((texts, late, line.shape[-1]), "f"), line], axis=1)
        line = silu(sum(line[:, i:i + count] * taps[:, i] for i in range(self.taps)))
        line = line.reshape(texts, count, -1, self.state)
        q, k, v = cp.split(line, [self.groups, 2 * self.groups], axis=2)
        write = sigmoid(a @ gains("ssm_beta.weight").T)
        soft = a @ gains("ssm_alpha.weight").T + gains("ssm_dt.bias")
        decay = cp.exp(gains("ssm_a") * cp.where(soft > 20, soft, cp.log1p(cp.exp(cp.minimum(soft, 20)))))
        read = carried(unit(k, self.tiny), unit(q, self.tiny), v, decay, write) / self.state ** 0.5
        gate = silu(self.product(name + "attn_gate.weight", a, condition)).reshape(read.shape)
        u = (rms(read, gains("ssm_norm.weight"), self.tiny) * gate)[:, :, self.order]
        return self.product(name + "ssm_out.weight", u.reshape(texts, count, -1), condition)

    def forward_part(self, name, x, condition):
        out = cp.empty_like(x)
        for text in range(len(x)):
            for start in range(0, x.shape[1], ROWS):
                part = x[text, start:start + ROWS]
                gate = silu(self.product(name + "ffn_gate.weight", part, condition))
                inner = gate * self.product(name + "ffn_up.weight", part, condition)
                out[text, start:start + ROWS] = self.product(name + "ffn_down.weight", inner, condition)
        return out

    def last(self, ids, conditions):
        """For each condition, the row of each position after the last block."""
        rows = self.turn(self.weights.table(LOOKUP, cp.asarray(ids)))
        rows *= self.signs[rows.shape[-1]]
        states = [rows.copy() for _ in conditions]
        for layer in range(self.layers):
            name = f"blk.{layer}."
            self.tables = {key: self.weights.table(key) for key in self.weights.tensors
                           if key.startswith(name) and self.weights.ternary(key)}
            mixer = self.recurrent if (layer + 1) % self.interval else self.attention
            before, after = (self.weights.gains(name + end)
                             for end in ("attn_norm.weight", "post_attention_norm.weight"))
            for state, condition in zip(states, conditions):
                state += mixer(name, rms(state, before, self.tiny), condition)
                state += self.forward_part(name, rms(state, after, self.tiny), condition)
        self.tables, table = {}, LOOKUP if self.tied else OUTPUT
        gains = self.weights.gains("output_norm.weight")
        return [self.entered(table, rms(state, gains, self.tiny), condition.activation)
                for state, condition in zip(states, conditions)]

    def scorer(self):
        """The function that gives the scores of a few rows."""
        table = self.weights.table(LOOKUP if self.tied else OUTPUT)
        return lambda rows: rows @ table.T
