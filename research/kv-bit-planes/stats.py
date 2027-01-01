"""Moyennes et covariances par couche et tete, sur les textes de calibrage 0 a 5."""
import numpy as np
from common import DATA, p, weights
import shaping

FIT, HELD = slice(0, 6), slice(6, 8)
k = np.load(DATA / "calib_k.npy", mmap_mode="r")
v = np.load(DATA / "calib_v.npy", mmap_mode="r")
q = np.load(DATA / "calib_q.npy", mmap_mode="r")
data = weights()


def moments(x, centre=None):
    x = x.reshape(-1, 128)
    m = x.mean(0) if centre is None else centre
    return m, (x - m).T @ (x - m) / len(x)


names = ("mk", "ck", "cq", "mv", "cv", "mo")
out = {n: np.zeros((28, 8, 128) if n in ("mk", "mv") else (28, 8, 128, 128), "f") for n in names}
rows, r2 = [], []
for layer in range(28):
    kl, vl, ql = np.array(k[layer]), np.array(v[layer]), np.array(q[layer])
    wo = p.expand(data, p.STEP * layer + p.OFF["o"], 2048, 2048)
    gram = [wo[:, 128 * g:128 * g + 128].T @ wo[:, 128 * g:128 * g + 128] for g in range(16)]
    for h in range(8):
        out["mk"][layer, h], out["ck"][layer, h] = moments(kl[FIT, h])
        out["mv"][layer, h], out["cv"][layer, h] = moments(vl[FIT, h])
        pair = ql[FIT, 2 * h:2 * h + 2].reshape(-1, 128)
        out["cq"][layer, h] = pair.T @ pair / len(pair)
        out["mo"][layer, h] = gram[2 * h] + gram[2 * h + 1]
        # Gain hors echantillon : covariances des textes 6 et 7
        ck, cv = (moments(x[HELD, h], out[m][layer, h])[1] for x, m in ((kl, "mk"), (vl, "mv")))
        held = ql[HELD, 2 * h:2 * h + 2].reshape(-1, 128)
        cq = held.T @ held / len(held)
        mo = out["mo"][layer, h]
        raw = (kl[HELD, h].reshape(-1, 128) ** 2).sum(-1).mean() / np.trace(ck)
        rows.append([raw] + [shaping.cost(*f(a, b), c, d) for a, b, c, d in
                    ((out["ck"][layer, h], out["cq"][layer, h], ck, cq),
                     (out["cv"][layer, h], mo, cv, mo)) for f in (shaping.diagonal, shaping.wush)])
        # V previsible depuis toutes les cles de la couche ? regression lineaire hors echantillon
    a = kl[FIT].transpose(0, 2, 1, 3).reshape(-1, 1024)
    b = vl[FIT].transpose(0, 2, 1, 3).reshape(-1, 1024)
    ma, mb = a.mean(0), b.mean(0)
    g = (a - ma).T @ (a - ma)
    w = np.linalg.solve(g + 0.1 * np.trace(g) / 1024 * np.eye(1024), (a - ma).T @ (b - mb))
    a, b = (x[HELD].transpose(0, 2, 1, 3).reshape(-1, 1024) for x in (kl, vl))
    r2.append(1 - ((b - mb - (a - ma) @ w) ** 2).sum() / ((b - mb) ** 2).sum())
np.savez(DATA / "stats.npz", **out)
rows = np.array(rows).reshape(28, 8, 5)
print("energie cle totale / centree", rows[..., 0].mean().round(2), rows[..., 0].max().round(2))
for i, n in enumerate(("K diagonale", "K wush", "V diagonale", "V wush"), 1):
    print(n, "cout relatif : moyenne geo", np.exp(np.log(rows[..., i]).mean()).round(3),
          "par tranche de couches", np.exp(np.log(rows[..., i]).mean(1)).reshape(7, 4).mean(1).round(3))
print("R2 V depuis K (1024 canaux, hors echantillon)", np.round(r2, 2))
