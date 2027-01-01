"""Formats de cache essayes a la longueur maximale, calcules sur la carte graphique.

Un format s'ecrit : p8, p6 (cles, groupes par page), g8, g4 (valeurs), short6 (matrice et moyenne calibrees
aux positions 0 a 512), wide6 (moyenne de la page, matrice calibree sur tout le contexte), cen5 (moyenne
calibree, sans matrice). short2of6 : les 2 premiers plans d'un code de 6 ; short0of5 : la
moyenne de la page seule ; b a la fin : la moyenne de la page est rendue exacte ;
e a la fin : niveaux inegaux et une seule echelle, voir nested.py."""
import re

import cupy as cp
import numpy as np

import codec
import nested
import shaping
from common import DATA, p
import tiers_math as tm

PAGE, SINK, OFFSETS = 128, 4, 32
FIT = slice(0, 6)                                     # textes de calibrage, 6 et 7 tenus a l'ecart
codec.np = tm.np = cp                               # les memes calculs, sur la carte


def turn(x, angle):
    """Tourne les paires (i, i + 64) de x (..., 128) des angles donnes (..., 64), sans gain."""
    a, b = x[..., :64], x[..., 64:]
    c, s = cp.cos(angle), cp.sin(angle)
    return cp.concatenate([a * c - b * s, b * c + a * s], -1)


def grouped(x, bits, group=16):
    """Arrondi symetrique par groupes de composantes, echelle FP16 : le qdq de la sonde, sur la carte."""
    a, limit = x.reshape(-1, group), (1 << (bits - 1)) - 1
    scale = (cp.abs(a).max(-1, keepdims=True) / limit).astype("e").astype("f")
    return (cp.clip(cp.rint(a / cp.where(scale == 0, 1, scale)), -limit, limit) * scale).reshape(x.shape)


def page_mean(x):
    """Moyenne de chaque page de positions, en FP16, repetee a chaque position. x (..., positions, 128)"""
    pages = x.reshape(*x.shape[:-2], -1, PAGE, x.shape[-1])
    mean = pages.mean(-2, keepdims=True).astype("e").astype("f")
    return cp.broadcast_to(mean, pages.shape).reshape(x.shape)


class Formats:
    def __init__(self, length):
        self.stats = dict(np.load(DATA / "stats.npz"))
        self.k = np.load(DATA / "calib_k.npy", mmap_mode="r")
        self.q = np.load(DATA / "calib_q.npy", mmap_mode="r")
        cos, sin = (cp.asarray(t[1].astype("d")) for t in p.angles(2))
        self.speed = cp.arctan2(sin, cos)             # angle de chaque paire pour une position
        rng = np.random.default_rng(7)
        self.offsets = cp.asarray(rng.integers(0, length - self.k.shape[3], OFFSETS), "d")
        self.made, self.last = {}, {}
        self.file = DATA / f"wide_{length}.npz"        # le calibrage ne depend que de la longueur
        self.ready = dict(np.load(self.file)) if self.file.exists() else None

    def prepare(self):
        """Calcule et garde les matrices de toutes les couches et tetes."""
        pairs = [[self.wide(layer, h) for h in range(8)] for layer in range(28)]
        np.savez(self.file, t=[[a for a, _ in row] for row in pairs], inv=[[b for _, b in row] for row in pairs])

    def wide(self, layer, h):
        """Matrice calibree sur des cles et des requetes replacees dans tout le contexte."""
        k = cp.asarray(self.k[layer][FIT, h, PAGE:])
        q = cp.asarray(self.q[layer][FIT, 2 * h:2 * h + 2, PAGE:]).reshape(-1, 128)
        ck, cq = cp.zeros((128, 128), "d"), cp.zeros((128, 128), "d")
        for offset in self.offsets:
            angle = (offset * self.speed).astype("f")
            a = turn(k, angle)
            a = (a - page_mean(a)).reshape(-1, 128).astype("d")
            b = turn(q, angle).astype("d")
            ck += a.T @ a / len(a)
            cq += b.T @ b / len(b)
        return shaping.wush(cp.asnumpy(ck) / OFFSETS, cp.asnumpy(cq) / OFFSETS)

    def space(self, side, kind, layer, h):
        """(moyenne ou None si elle vient de la page, matrice, inverse)"""
        key = side, kind, layer, h
        if key not in self.made:
            s, eye = self.stats, np.eye(128, dtype="f")
            if kind == "wide":
                mean, pair = None, (self.ready["t"][layer, h], self.ready["inv"][layer, h])
            else:
                mean = s["m" + side][layer, h]
                cov, metric = s["c" + side][layer, h], s["cq" if side == "k" else "mo"][layer, h]
                pair = shaping.wush(cov, metric) if kind == "short" else (eye, eye)
            self.made[key] = tuple(None if t is None else cp.asarray(t) for t in (mean, *pair))
        return self.made[key]

    def code(self, side, spec, layer, x, sink=SINK):
        """x (tetes, positions, 128) ; rend la reconstruction. Les `sink` premieres positions restent en FP16."""
        if spec == "f32":
            return x
        if spec[0] in "pg" and spec[1:].isdigit():
            if spec[0] == "p":
                return tm.paged(x[None], int(spec[1:]), 16)[0]
            return grouped(x, int(spec[1:]))
        kind, n, full, level, uneven = re.fullmatch(r"([a-z]+?)(\d)(?:of(\d))?(b?)(e?)", spec).groups()
        y = cp.empty_like(x)
        for h in range(len(x)):
            if full and n == "0":                     # aucun plan : la moyenne de la page seule
                y[h] = page_mean(x[h])
                continue
            mean, t, inv = self.space(side, kind, layer, h)
            mean = page_mean(x[h]) if mean is None else mean
            z = (x[h] - mean) @ t.T
            if uneven:
                y[h] = nested.decode(nested.encode(z, int(full or n), cp), int(full or n), int(n), cp) @ inv.T + mean
                y[h] += page_mean(x[h] - y[h]) if level else 0
                continue
            key = side, kind, int(full or n), h, sink
            if self.last.get(key, (None,))[0] is not x:          # un code complet sert a tous ses prefixes
                self.last[key] = (x, *codec.encode(z, key[2], widths=(1.0,)))
            b, s = self.last[key][1:]
            if full:
                b = b[:, :int(n)]
                s = codec.solve(z, b)
            y[h] = codec.decode(b, s) @ inv.T + mean
            if level:                                 # l'erreur moyenne de la page est rendue nulle
                y[h] += page_mean(x[h] - y[h])
        y[:, :sink] = x[:, :sink].astype("e")
        return y
