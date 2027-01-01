"""Passe exacte d'un texte entier : garde les cles, les valeurs, les memoires recurrentes et les etats de sortie.

Usage : exact.py modele longueur texte   (modele : 4B ou 9B). La passe s'arrete apres BUDGET secondes et reprend a la couche
suivante au prochain lancement ; code de sortie 5 tant qu'elle n'est pas finie. Le cache exact est en FP16, comme dans
llama.cpp : c'est lui que l'attention lit, et lui que le juge compresse."""
import os
import sys
import time
from pathlib import Path

import cupy as cp
import numpy as np

from blocks import Layer, attend
from model import Model, rms

DATA, BUDGET, CHUNK = Path(os.environ["KV_PLANES_DATA"]), float(os.environ.get("BUDGET", 140)), 4096
KEPT = (4096, 512)                                       # memoires recurrentes gardees a ces distances de la fin
FILES = {"4B": "Ternary-Bonsai-2-4B", "9B": "Ternary-Bonsai-2-9B", "27B": "Ternary-Bonsai-2.5-27B"}


def opened(tag):
    return Model(Path(os.environ["HYB_MODELS"]) / f"{FILES[tag]}-PTQ1_0.gguf")


def folder(tag, length, text):
    return DATA / "hyb" / f"{tag}_{length}_{text}"


def half(x):
    return x.astype("e").astype("f")


def spans(length, step=CHUNK):
    """Morceaux de texte ; les distances KEPT a la fin sont toujours des bords."""
    edges = sorted({*range(0, length, step), length, *(length - n for n in KEPT if n < length)})
    return list(zip(edges, edges[1:]))


def attention(layer, h, out, home):
    """Ajoute l'attention exacte a h, sur place, et garde les cles et les valeurs."""
    m, length = layer.m, len(h)
    step = max(128, min(2048, int(1.2e9 / 4 / (m.heads // m.kv) / length) // 128 * 128))
    k, v = (cp.empty((m.kv, length, m.head), "f") for _ in range(2))
    for lo, hi in spans(length, step):
        x = cp.asarray(h[lo:hi])
        q, gate, a, b = layer.project(x, lo)
        k[:, lo:hi], v[:, lo:hi] = half(a), half(b)
        x += layer.leave(attend(q, k[:, :hi], v[:, :hi], lo), gate)
        h[lo:hi] = cp.asnumpy(x + layer.feed(x))
    for name, x in (("k", k), ("v", v)):
        np.save(home / f"{name}{layer.index}.npy", cp.asnumpy(x.astype("e")))


def recurrence(layer, h, home):
    length, state = len(h), layer.fresh()
    for lo, hi in spans(length):
        if length - lo in KEPT:
            np.savez(home / f"state{layer.index}_{length - lo}.npz", **{n: cp.asnumpy(x) for n, x in state.items()})
        x = cp.asarray(h[lo:hi])
        x += layer.recur(x, state)
        h[lo:hi] = cp.asnumpy(x + layer.feed(x))


def run(tag, length, text):
    start, model, home = time.time(), opened(tag), folder(tag, length, text)
    home.mkdir(parents=True, exist_ok=True)
    mark, rest = home / "layer.txt", home / "h.npy"
    if (home / "last.npy").exists():
        return 0
    first = int(mark.read_text()) if mark.exists() else 0
    if first:
        h = np.load(rest)
    else:
        ids = np.load(DATA / f"hyb_ids_{length}.npy")[text]
        h = np.concatenate([cp.asnumpy(model.lookup(ids[lo:lo + CHUNK])) for lo in range(0, length, CHUNK)])
    for index in range(first, model.layers):
        began = time.time()
        layer = Layer(model, index)
        attention(layer, h, None, home) if layer.attends else recurrence(layer, h, home)
        del layer
        cp.get_default_memory_pool().free_all_blocks()
        if index < 4:
            print("couche", index, round(time.time() - began, 1), "s", flush=True)
        if index + 1 < model.layers and time.time() - start + 1.3 * (time.time() - began) > BUDGET:
            np.save(rest, h)
            mark.write_text(str(index + 1))
            print("arret avant la couche", index + 1, round(time.time() - start), "s")
            return 5
    gain = model.table("output_norm.weight")
    np.save(home / "last.npy", np.concatenate([cp.asnumpy(rms(cp.asarray(h[lo:lo + CHUNK]), gain, model.eps)) for lo in range(0, length, CHUNK)]))
    rest.unlink(missing_ok=True)
    print("exact", tag, length, "texte", text, round(time.time() - start), "s")
    return 0


if __name__ == "__main__":
    sys.exit(run(sys.argv[1], int(sys.argv[2]), int(sys.argv[3])))
