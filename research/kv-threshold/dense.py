"""Bonsai 1.7B on the graphics card: a whole text at once, under several conditions.

The graph is the one of the edge probe (research/edge/model_probe.py), which reads the same
file with numpy: the turn of the positions comes from it. Every condition reads the same
weights, and only what its name says changes.
"""
import sys
from pathlib import Path

import cupy as cp

from formats import steps
from reading import mixed

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "edge"))
from model_probe_math import angles  # noqa: E402

LOOKUP, LEVELS = "token_embd.weight", 8
# Rows of a product held at once in the feed-forward part.
ROWS = 1 << 14


def activated(x, group):
    """The 8-bit rounding of the activations, whole steps by groups, with a 32-bit scale."""
    if not group:
        return x
    part, limit = x.reshape(-1, group), (1 << LEVELS - 1) - 1
    scale = cp.abs(part).max(-1, keepdims=True) / limit
    return (cp.clip(cp.rint(part / cp.where(scale == 0, 1, scale)), -limit, limit) * scale).reshape(x.shape)


def rms(x, gains, tiny=1e-6):
    return x * (1 / cp.sqrt((x * x).mean(-1, keepdims=True) + tiny)) * gains


def turned(x, turn):
    low, high = cp.split(x, 2, axis=-1)
    cosine, sine = turn
    return cp.concatenate([low * cosine - high * sine, high * cosine + low * sine], axis=-1)


class Dense:
    def __init__(self, weights):
        self.weights, key = weights, lambda name: weights.keys["qwen3." + name]
        self.layers, self.width = key("block_count"), key("embedding_length")
        self.heads, self.shared = key("attention.head_count"), key("attention.head_count_kv")
        self.size = key("attention.key_length")
        self.vocabulary = weights.tensors[LOOKUP][1][1]

    def head(self, x, count):
        return x.reshape(*x.shape[:-1], count, self.size).swapaxes(-2, -3)

    def attention(self, name, x, turn, condition):
        w, group = self.weights, condition.activation
        x = activated(x, group)
        q = self.head(x @ self.tables["attn_q"].T, self.heads)
        k = self.head(x @ self.tables["attn_k"].T, self.shared)
        v = self.head(x @ self.tables["attn_v"].T, self.shared)
        q = turned(rms(q, w.gains(name + "attn_q_norm.weight")), turn)
        k = turned(rms(k, w.gains(name + "attn_k_norm.weight")), turn)
        y = mixed(q, k, v, condition.keys, condition.values, condition.page).swapaxes(-2, -3)
        return activated(y.reshape(*x.shape[:-1], -1), group) @ self.tables["attn_output"].T

    def forward_part(self, x, condition):
        group, flat = condition.activation, x.reshape(-1, x.shape[-1])
        for start in range(0, len(flat), ROWS):
            part = activated(flat[start:start + ROWS], group)
            gate = part @ self.tables["ffn_gate"].T
            inner = gate / (1 + cp.exp(-cp.clip(gate, -80, 80))) * (part @ self.tables["ffn_up"].T)
            flat[start:start + ROWS] = activated(inner, group) @ self.tables["ffn_down"].T
        return flat.reshape(x.shape)

    def last(self, ids, conditions):
        """For each condition, the row of each position after the last block."""
        states = [self.weights.table(LOOKUP, cp.asarray(ids)) for _ in conditions]
        turn = tuple(cp.asarray(part) for part in angles(ids.shape[1]))
        for layer in range(self.layers):
            name = f"blk.{layer}."
            self.tables = {part: self.weights.table(f"{name}{part}.weight") for part in
                           ("attn_q", "attn_k", "attn_v", "attn_output", "ffn_gate", "ffn_up", "ffn_down")}
            before = self.weights.gains(name + "attn_norm.weight")
            after = self.weights.gains(name + "ffn_norm.weight")
            for state, condition in zip(states, conditions):
                state += self.attention(name, rms(state, before), turn, condition)
                state += self.forward_part(rms(state, after), condition)
        gains = self.weights.gains("output_norm.weight")
        return [activated(rms(state, gains), condition.activation)
                for state, condition in zip(states, conditions)]

    def scorer(self):
        """The function that gives the scores of a few rows, without the padding of the file."""
        table = self.weights.table(LOOKUP)
        return lambda rows: rows @ table.T
