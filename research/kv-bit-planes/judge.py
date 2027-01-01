"""KL et accord sur les 128 dernieres positions de chaque texte. Usage : judge.py cles/valeurs ..."""
import os
import sys
import time
import numpy as np
from common import DATA, p, weights

start, names = time.time(), sys.argv[1:]
data = weights()
SET = os.environ.get("SET", "judge")
ids = np.load(DATA / f"{SET}_ids.npy")
final = np.load(DATA / f"{SET}_h.npy")
TEXTS, LENGTH, NEW = len(ids), ids.shape[1], 128
SPLIT = LENGTH - NEW


def prefix(side, spec):
    if spec == "f32":
        return np.load(DATA / f"{SET}_{side}.npy", mmap_mode="r")[..., :SPLIT, :]
    return np.load(DATA / f"{SET}_hat_{side}_{spec}.npy", mmap_mode="r")


# Forme d'un essai : cles/valeurs[@part raffinee en %][signe du biais + ou -]
FINE = os.environ.get("FINE", "wush5/wush4")
plans = []
for n in names:
    sign = {"+": 0.5, "-": -0.5}.get(n[-1], 0.0)
    body = n.rstrip("+-ho")
    base, _, part = body.partition("@")
    plans.append((base, float(part or 0) / 100, sign))
lucky = np.random.default_rng(5)                      # suffixe h : choix au hasard ; o : oracle F32
past = [[prefix(s, spec) for s, spec in zip("kv", base.split("/"))] for base, _, _ in plans]
fine = [prefix(s, spec) for s, spec in zip("kv", FINE.split("/"))] if any(f for _, f, _ in plans) else None
exact = prefix("k", "f32")
SINK = 4
touched = {}
late = tuple(z[SPLIT:] for z in p.angles(LENGTH))
count = [0, 0]


def cache(x, key):
    side = int(not key)
    layer = count[side]
    count[side] += 1
    return np.concatenate([np.stack([a[side][layer].astype("f") for a in past]), x], axis=-2)


mask = np.triu(np.ones((NEW, LENGTH), bool), SPLIT + 1)


def attention(q, k, v):
    layer, out = count[0] - 1, []
    root = np.float32(1 / np.sqrt(128))
    for m, (_, part, sign) in enumerate(plans):
        pair = q[m].reshape(TEXTS, 8, 2 * NEW, 128)
        z = (pair @ k[m].swapaxes(-1, -2)) * root
        if sign:                                      # variance du score grossier, covariance d'erreur par tete
            e = (k[m][..., SINK:SPLIT, :] - exact[layer][..., SINK:SPLIT, :])
            cov = e.swapaxes(-1, -2) @ e / (SPLIT - SINK)
            var = ((pair @ cov) * pair).sum(-1, keepdims=True) / 128
            z[..., SINK:SPLIT] += sign * var
        vm, pick = v[m], None
        if part:
            keep = int(round(part * SPLIT))
            old = z[..., :SPLIT]
            pick = np.zeros(old.shape, bool)
            rule = old
            if names[m].endswith("h"):
                rule = lucky.random(old.shape, "f")
            elif names[m].endswith("o"):
                rule = pair @ np.array(exact[layer]).swapaxes(-1, -2)
            np.put_along_axis(pick, np.argpartition(-rule, keep, axis=-1)[..., :keep], True, -1)
            sharp = (pair @ fine[0][layer].astype("f").swapaxes(-1, -2)) * root
            z[..., :SPLIT] = np.where(pick, sharp, old)
            head = pick.reshape(TEXTS, 16, NEW, SPLIT)
            touched.setdefault(names[m], []).append([head.reshape(TEXTS, 16, NEW, -1, w).any(-1).mean() for w in (16, 128)])
        z = z.reshape(TEXTS, 16, NEW, LENGTH)
        z[..., mask] = -np.inf
        a = np.exp(z - z.max(-1, keepdims=True))
        a /= a.sum(-1, keepdims=True)
        a = a.reshape(TEXTS, 8, 2 * NEW, LENGTH)
        y = a @ vm
        if part:
            y += (a[..., :SPLIT] * pick) @ (fine[1][layer].astype("f") - vm[..., :SPLIT, :])
        out.append(y.reshape(TEXTS, 16, NEW, 128).swapaxes(-3, -2).reshape(TEXTS, NEW, 2048))
    return np.stack(out)


p.angles, p.cache, p.attention, p.MODES = (lambda n: late), cache, attention, tuple(names)
h = np.concatenate([final[None], p.trunk(data, ids[:, SPLIT:])])
p.MODES = ("reference",) + tuple(names)


def shards():
    for i in range(0, p.VOCAB, 4096):
        yield p.project(h, p.expand(data, 5953312 + 288 * i, min(4096, p.VOCAB - i), 2048))


top, kl = p.metrics(shards())
for m, name in enumerate(names, 1):
    same = (top[m] == top[0]).sum(-1)
    print(f"RES {name:14s} accord {same.sum():4d}/{same.sum() * 0 + top[0].size} {same.tolist()} KL {kl[m].mean():.6f} "
          f"par texte {[round(float(x), 5) for x in kl[m].mean(-1)]} p95 {np.quantile(kl[m], .95):.4f}")
if (DATA / f"{SET}_digits.npy").exists():
    mark = np.load(DATA / f"{SET}_digits.npy")[:, SPLIT + 1:]
    good = top[:, :, :-1] == ids[None, :, SPLIT + 1:]
    for m, name in enumerate(p.MODES):
        whole = [good[m, t][mark[t] == i].all() for t in range(TEXTS) for i in range(1, 5)]
        print(f"CHIFFRES {name:14s} {good[m][mark > 0].sum()}/{(mark > 0).sum()} nombres entiers {sum(whole)}/{len(whole)}")
for name, t in touched.items():
    print("PAGES", name, "part des pages de 16 et de 128 positions touchees par tete et requete", np.mean(t, 0).round(3))
print(round(time.time() - start, 1), "s")
