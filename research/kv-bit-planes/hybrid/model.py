"""Lecture d'un fichier hybride (Ternary-Bonsai 4B, 9B, 27B) et produits de ses tables sur la carte graphique.

Definitions : docs/HYBRID.md. Une table est gardee comme le fichier la donne, W_f = W D H : le produit W x se fait donc
en tournant l'entree, W_f (H (D x)). Rien n'est partage avec le moteur ni avec scripts/hybrid_*.py."""
import mmap
import struct
from pathlib import Path

import cupy as cp
import numpy as np

KINDS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
TEXT, LIST, TERNARY, PLAIN = 8, 9, 143, 0
STAGES = ((0, 16, 5), (16, 8, 5), (24, 2, 4))           # premier octet, octets, chiffres de base 3 par octet
DIGITS = np.array([[(b * 3 ** n % 256 * 3 >> 8) - 1 for n in range(5)] for b in range(256)], "i1")


def header(data):
    """Cles et tenseurs (sorte, tailles, place) d'un fichier GGUF v3."""
    at = 4

    def take(code):
        nonlocal at
        value = struct.unpack_from("<" + code, data, at)[0]
        at += struct.calcsize("<" + code)
        return value

    def text():
        nonlocal at
        size = take("Q")
        at += size
        return data[at - size:at].decode("utf-8")

    def value(kind):
        if kind == TEXT:
            return text()
        if kind == LIST:
            inner, count = take("I"), take("Q")
            return [value(inner) for _ in range(count)]
        return take(KINDS[kind])

    assert data[:4] == b"GGUF" and take("I") == 3
    tensors, pairs = take("Q"), take("Q")
    keys = {text(): value(take("I")) for _ in range(pairs)}
    found = {text(): ([take("Q") for _ in range(take("I"))], take("I"), take("Q")) for _ in range(tensors)}
    start = -(-at // 32) * 32
    return keys, {name: (kind, sizes, start + place) for name, (sizes, kind, place) in found.items()}


def hadamard(n):
    h = np.ones((1, 1))
    while len(h) < n:
        h = np.block([[h, h], [h, -h]])
    return cp.asarray(h / n ** 0.5, "f")


def rms(x, gain, eps):
    return x / cp.sqrt((x * x).mean(-1, keepdims=True) + eps) * gain


class Model:
    def __init__(self, path):
        with Path(path).open("rb") as f:
            self.data = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        keys, self.tensors = header(self.data)
        own, turned = (lambda name: keys["qwen35." + name]), (lambda name, other=None: keys.get("prism.hadamard." + name, other))
        self.layers, self.width, self.context = own("block_count"), own("embedding_length"), own("context_length")
        self.heads, self.kv, self.head = (own("attention." + n) for n in ("head_count", "head_count_kv", "key_length"))
        self.turning, self.base = own("rope.dimension_count"), own("rope.freq_base")
        self.eps, self.every = own("attention.layer_norm_rms_epsilon"), own("full_attention_interval")
        self.size, self.key_heads, self.value_heads = own("ssm.state_size"), own("ssm.group_count"), own("ssm.time_step_rank")
        assert own("ssm.conv_kernel") == 4 and sum(own("rope.dimension_sections")) == self.turning // 2
        self.block, self.tied, self.grouped = turned("block_size"), turned("tied_output", False), turned("gdn_v_grouped", False)
        self.folded, values, self.signs = set(turned("weight_names")), turned("sign_values"), {}
        for width in turned("sign_widths"):
            self.signs[width], values = cp.asarray(values[:width], "f"), values[width:]
        assert turned("inverse_weight_names") == ["token_embd.weight"] and not values
        self.output = "token_embd.weight" if self.tied else "output.weight"
        half = self.block.bit_length() // 2
        self.pair = hadamard(self.block >> half), hadamard(1 << half)
        self.digits = cp.asarray(DIGITS)

    def attends(self, layer):
        return (layer + 1) % self.every == 0

    def rotate(self, x):
        """Chaque groupe de `block` valeurs multiplie par la matrice de Hadamard, ecrite en produit de deux petites."""
        a, b = self.pair
        y = (x.reshape(-1, len(b)) @ b).reshape(-1, len(a), len(b)).swapaxes(1, 2).reshape(-1, len(a)) @ a
        return y.reshape(-1, len(b), len(a)).swapaxes(1, 2).reshape(x.shape)

    def enter(self, x):
        """H (D x) : ce que recoivent toutes les tables d'une meme entree."""
        return self.rotate(x * self.signs[x.shape[-1]])

    def table(self, name, rows=slice(None)):
        """Lignes d'une table, en 32 bits, dans la base du fichier."""
        kind, sizes, place = self.tensors[name]
        if kind == PLAIN:
            return cp.asarray(np.frombuffer(self.data, "<f4", int(np.prod(sizes)), place).reshape(sizes[::-1]))
        assert kind == TERNARY and (name in self.folded or name == "token_embd.weight")
        width, blocks = sizes[0], sizes[0] // 128
        raw = cp.asarray(np.frombuffer(self.data, "u1", sizes[1] * blocks * 28, place).reshape(sizes[1], blocks, 28)[rows])
        parts = [self.digits[raw[..., first:first + count], :digits].swapaxes(-1, -2).reshape(*raw.shape[:2], -1)
                 for first, count, digits in STAGES]
        scale = raw[..., 26:].copy().view("<e").astype("f")
        return (cp.concatenate(parts, -1) * scale).reshape(-1, width)

    def lookup(self, ids):
        """Entree du modele : D (H z) pour la ligne z de chaque token."""
        known, place = np.unique(np.asarray(ids), return_inverse=True)
        return (self.rotate(self.table("token_embd.weight", known)) * self.signs[self.width])[cp.asarray(place)]

    def scores(self, last, step=16384):
        """Notes de tous les tokens pour des etats de sortie deja normes."""
        x, rows = self.enter(last), self.tensors[self.output][1][1]
        return cp.concatenate([x @ self.table(self.output, slice(at, at + step)).T for at in range(0, rows, step)], -1)
