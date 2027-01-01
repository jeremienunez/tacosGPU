"""Matrices des cles et des valeurs, calibrees sur quatre textes que le juge ne voit pas.

Usage : calibrate.py modele. Les cles et les requetes sont replacees a des positions tirees dans tout le contexte declare :
seules les 64 premieres valeurs tournent ; les matrices s les separent des 192 autres, pour l'essai s6. Le poids d'une erreur sur une valeur tient compte de la porte et de attn_output."""
import sys
import time

import cupy as cp
import numpy as np

from blocks import Layer, attend, sigmoid
from exact import DATA, half, opened
sys.path.append(str(__import__("pathlib").Path(__file__).resolve().parents[1]))
import shaping  # noqa: E402

PAGE, OFFSETS, CHUNK = 128, 8, 4096


def centred(x):
    """x (positions, d) sans la moyenne de chaque page."""
    pages = x.reshape(-1, PAGE, x.shape[-1])
    return (pages - pages.mean(1, keepdims=True)).reshape(x.shape)


def square(x):
    return (x.T @ x).astype("d") / len(x)


def apart(cx, cq, cut):
    """Deux matrices independantes, pour les valeurs qui tournent et pour les autres, rangees dans une seule."""
    made = np.zeros((2, *cx.shape), "f")
    for part in (slice(0, cut), slice(cut, None)):
        made[0][part, part], made[1][part, part] = shaping.wush(cx[part, part], cq[part, part])
    return made


def run(tag):
    start, model = time.time(), opened(tag)
    texts = np.load(DATA / "hyb_calibration.npy")
    hs = [cp.concatenate([model.lookup(ids[lo:lo + CHUNK]) for lo in range(0, len(ids), CHUNK)]) for ids in texts]
    rng, made = np.random.default_rng(7), {}
    for index in range(model.layers):
        layer = Layer(model, index)
        d, share = model.head, model.heads // model.kv
        cov = {n: cp.zeros((model.kv, d, d), "d") for n in ("k", "q", "v")}
        gates = cp.zeros((model.heads, d, d), "d")
        for h in hs:
            state, ks, vs = None if layer.attends else layer.fresh(), [], []
            for lo in range(0, len(h), CHUNK):
                x = h[lo:lo + CHUNK]
                if not layer.attends:
                    x += layer.recur(x, state)
                else:
                    q, gate, k, v = layer.project(x, lo)
                    ks.append(half(k)), vs.append(half(v))
                    x += layer.leave(attend(q, cp.concatenate(ks, 1), cp.concatenate(vs, 1), lo), gate)
                    for far in rng.integers(0, model.context - len(h), OFFSETS):        # tourner encore, c'est se placer plus loin
                        a, b = (far_turn(layer, t, int(far)) for t in (k, q))
                        for g in range(model.kv):
                            cov["k"][g] += square(centred(a[g]))
                            cov["q"][g] += square(b[share * g:share * (g + 1)].reshape(-1, d))
                    for g in range(model.kv):
                        cov["v"][g] += square(centred(v[g]))
                    for i in range(model.heads):
                        gates[i] += square(sigmoid(gate[:, i]))
                x += layer.feed(x)
        if layer.attends:
            table = (model.rotate(layer.w["attn_output"]) * model.signs[model.heads * d]).reshape(-1, model.heads, d)
            weight = [sum(gates[i] * square(table[:, i]) for i in range(share * g, share * (g + 1))) for g in range(model.kv)]
            for side, metric in (("k", cov["q"]), ("v", weight)):
                pairs = [shaping.wush(cp.asnumpy(cov[side][g]), cp.asnumpy(metric[g])) for g in range(model.kv)]
                made[f"{side}{index}"], made[f"{side}{index}i"] = (np.array([p[i] for p in pairs]) for i in (0, 1))
            pairs = [apart(cp.asnumpy(cov["k"][g]), cp.asnumpy(cov["q"][g]), model.turning) for g in range(model.kv)]
            made[f"s{index}"], made[f"s{index}i"] = (np.array([p[i] for p in pairs]) for i in (0, 1))
        del layer
        cp.get_default_memory_pool().free_all_blocks()
    np.savez(DATA / f"hyb_matrices_{tag}.npz", **made)
    print("matrices", tag, len(made) // 6, "couches", round(time.time() - start), "s")


def far_turn(layer, x, far):
    """Ajoute `far` a la position de chaque ligne de x (tetes, positions, d)."""
    half_, d = layer.m.turning // 2, x.shape[-1]
    angle = far * layer.m.base ** (-np.arange(half_) / half_)
    c, s = (cp.asarray(f(angle), "f") for f in (np.cos, np.sin))
    a, b = x[..., :half_], x[..., half_:2 * half_]
    return cp.concatenate([a * c - b * s, a * s + b * c, x[..., 2 * half_:]], -1)


if __name__ == "__main__":
    run(sys.argv[1])
