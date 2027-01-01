"""Controle du calcul exact contre llama.cpp de PrismML : memes premiers choix, meme ecart entre les deux premiers.

Usage : control.py modele.gguf reference.tsv"""
import sys
import time

import cupy as cp
import numpy as np

from blocks import Layer, attend
from model import Model, rms


def states(model, ids, cut):
    """Etats de sortie d'un texte court, calcules en deux morceaux pour controler aussi les memoires."""
    h, parts = model.lookup(ids), (slice(0, cut), slice(cut, len(ids)))
    for index in range(model.layers):
        layer, out = Layer(model, index), []
        state, k, v = (None, [], []) if layer.attends else (layer.fresh(), None, None)
        for part in parts:
            x = h[part]
            if layer.attends:
                q, gate, *new = layer.project(x, part.start)
                k.append(new[0]), v.append(new[1])
                x = x + layer.leave(attend(q, cp.concatenate(k, 1), cp.concatenate(v, 1), part.start), gate)
            else:
                x = x + layer.recur(x, state)
            out.append(x + layer.feed(x))
        h = cp.concatenate(out)
    return rms(h, model.table("output_norm.weight"), model.eps)


if __name__ == "__main__":
    start, lines = time.time(), [line.rstrip("\n").split("\t") for line in open(sys.argv[2])]
    prompt, tokens = ([int(t) for t in next(x[1] for x in lines if x[0] == name).split(",")] for name in ("prompt", "tokens"))
    steps = [(int(x[2]), float(x[3]), int(x[4]), float(x[5])) for x in lines if x[0] == "step"]
    model = Model(sys.argv[1])
    last = states(model, prompt + tokens[:-1], len(prompt) + 7)[len(prompt) - 1:]
    z = model.scores(last).astype("d")
    z -= cp.log(cp.exp(z - z.max(-1, keepdims=True)).sum(-1, keepdims=True)) + z.max(-1, keepdims=True)
    first, two = cp.asnumpy(z.argmax(-1)), cp.asnumpy(cp.partition(z, z.shape[-1] - 2, -1)[:, -2:])
    same = first == np.array([s[0] for s in steps])
    for i in np.flatnonzero(~same):
        print("etape", i, "choix", first[i], "reference", steps[i])
    gap = np.array([float(z[i, s[0]]) - s[1] for i, s in enumerate(steps)])
    lead = np.array([float(z[i, s[0]] - z[i, s[2]]) - (s[1] - s[3]) for i, s in enumerate(steps)])
    print(f"{sys.argv[1].split('/')[-1]} : {same.sum()} choix identiques sur {len(steps)} ; ecart de log-probabilite "
          f"median {np.median(abs(gap)):.4f}, le plus grand {abs(gap).max():.4f} ; avance sur le deuxieme, ecart le plus "
          f"grand {abs(lead).max():.4f} ; {time.time() - start:.0f} s, {cp.get_default_memory_pool().total_bytes() >> 20} Mio")
