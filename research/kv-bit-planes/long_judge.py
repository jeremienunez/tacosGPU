"""Juge des caches compresses sur un texte tres long, sur la carte graphique, en une passe.

Usage : long_judge.py jeu texte cles/valeurs[@part][h] ...   ou   long_judge.py jeu calibre|bilan
A chaque couche : le prefixe exact est calcule, compresse dans chaque format, puis lu par les 128 dernieres
positions de chaque essai. @5 : relecture du code complet sur 5 % des positions. h : positions au hasard."""
import sys
import time

import cupy as cp
import numpy as np

from common import DATA, p, weights

NEW, CHUNK, ROOT, EMB = 128, 2048, np.float32(128 ** -0.5), 5953312


def expand(data, off, rows, cols):
    raw = cp.asarray(data[off:off + rows * (cols // 128) * 18]).reshape(rows, cols // 128, 18)
    scale = raw[..., :2].copy().view("<f2").astype("f")
    bits = (raw[..., 2:, None] >> cp.arange(8, dtype="u1")) & 1
    return ((bits.reshape(rows, cols // 128, 128).astype("f") * 2 - 1) * scale).reshape(rows, cols)


def norm(x, gain):
    return x / cp.sqrt((x * x).mean(-1, keepdims=True) + 1e-6) * gain


def heads(x, weight, gain=None, turn=None):
    z = (x @ weight.T).reshape(*x.shape[:-1], -1, 128)
    if gain is not None:
        z = norm(z, gain)
    z = z.swapaxes(-2, -3)
    if turn is not None:
        a, b, (c, s) = z[..., :64], z[..., 64:], turn
        z = cp.concatenate([a * c - b * s, b * c + a * s], -1)
    return z


def soft(z):
    z -= z.max(-1, keepdims=True)
    z = cp.exp(z, out=z)
    z /= z.sum(-1, keepdims=True)
    return z


def later(n):
    return cp.triu(cp.full((n, n), -cp.inf, "f"), 1)


def exact(q, k, v):
    out = cp.empty_like(q)
    for g in range(8):
        for lo in range(0, q.shape[1], CHUNK):
            hi = min(lo + CHUNK, q.shape[1])
            z = (q[2 * g:2 * g + 2, lo:hi] @ k[g, :hi].T) * ROOT
            z[..., lo:hi] += later(hi - lo)
            out[2 * g:2 * g + 2, lo:hi] = soft(z) @ v[g, :hi]
    return join(out)


def join(y):
    return y.swapaxes(0, 1).reshape(y.shape[1], 2048)


def trial(q, new, rough, fine, part, chance):
    """Une attention des 128 nouvelles positions sur un prefixe compresse ; rend aussi les pages touchees."""
    pair, past = q.reshape(8, 2 * NEW, 128), rough[0].shape[1]
    old = (pair @ rough[0].swapaxes(-1, -2)) * ROOT
    recent = (pair @ new[0].swapaxes(-1, -2)) * ROOT + cp.tile(later(NEW), (2, 1))
    pages = None
    if part:
        keep = int(round(part * past))
        rule = cp.random.random(old.shape, "f") if chance else old
        pick = rule >= cp.partition(rule, past - keep, -1)[..., past - keep:past - keep + 1]
        old = cp.where(pick, (pair @ fine[0].swapaxes(-1, -2)) * ROOT, old)
        pages = [float(pick.reshape(8, 2 * NEW, -1, w).any(-1).mean()) for w in (16, 128)]
    a = soft(cp.concatenate([old, recent], -1))
    y = a[..., :past] @ rough[1] + a[..., past:] @ new[1]
    if part:
        y += (a[..., :past] * pick) @ (fine[1] - rough[1])
    return join(y.reshape(16, NEW, 128)), pages


def parse(name):
    body = name.rstrip("h")
    base, _, part = body.partition("@")
    return tuple(base.split("/")), float(part or 0) / 100, name.endswith("h")


def run(tag, text, names):
    from long_formats import Formats, fine_of
    start, data = time.time(), weights()
    ids = np.load(DATA / f"{tag}_ids.npy")[text]
    length, past, plans = len(ids), len(ids) - NEW, [parse(n) for n in names]
    formats = Formats(length)
    cp.random.seed(5)
    full = [cp.asarray(t) for t in p.angles(length)]
    late = [t[past:] for t in full]
    h = cp.asarray(p.expand(data, EMB, p.VOCAB, 2048, ids))
    tries = cp.repeat(h[None, past:], len(plans), 0)
    wanted = [sorted({f(s[i]) for s, part, _ in plans for f in ((str, fine_of) if part else (str,))}) for i in (0, 1)]
    lost, pages = {}, {n: [] for n in names}
    for layer in range(28):
        def vec(key, n=2048):
            return cp.asarray(np.frombuffer(data, "<f4", n, p.STEP * layer + p.OFF[key]))
        w = {key: expand(data, p.STEP * layer + p.OFF[key], rows, cols) for key, rows, cols in
             (("q", 2048, 2048), ("k", 1024, 2048), ("v", 1024, 2048), ("o", 2048, 2048),
              ("gate", 6144, 2048), ("up", 6144, 2048), ("down", 2048, 6144))}
        pre, post, qn, kn = vec("pre"), vec("post"), vec("qnorm", 128), vec("knorm", 128)

        def project(x, turn):
            x = norm(x, pre)
            return heads(x, w["q"], qn, turn), heads(x, w["k"], kn, turn), heads(x, w["v"])

        def feed(x):
            x = norm(x, post)
            gate = x @ w["gate"].T
            return (gate * (x @ w["up"].T) / (1 + cp.exp(-cp.clip(gate, -80, 80)))) @ w["down"].T

        q, k, v = project(h, full)
        made = []
        for side, real, specs in zip("kv", (k[:, :past], v[:, :past]), wanted):
            made.append({s: formats.code(side, s, layer, real) for s in specs})
            for s in specs:                            # erreur au carre du premier et du dernier quart
                gap, size = (made[-1][s] - real) ** 2, real ** 2
                row = [float(t[:, part].sum()) for part in (slice(0, past // 4), slice(-(past // 4), None)) for t in (gap, size)]
                lost[side + ":" + s] = lost.get(side + ":" + s, 0) + np.array(row)
        qs, ks, vs = project(tries, late)
        for m, (spec, part, chance) in enumerate(plans):
            rough = [made[i][spec[i]] for i in (0, 1)]
            fine = [made[i][fine_of(spec[i])] for i in (0, 1)] if part else None
            y, seen = trial(qs[m], (ks[m], vs[m]), rough, fine, part, chance)
            tries[m] += y @ w["o"].T
            if part:
                pages[names[m]].append(seen)
        tries += feed(tries)
        h += exact(q, k, v) @ w["o"].T
        for lo in range(0, length, CHUNK):
            h[lo:lo + CHUNK] += feed(h[lo:lo + CHUNK])
    last = cp.asarray(np.frombuffer(data, "<f4", 2048, 5945120))
    out = norm(cp.concatenate([h[None, past:], tries]), last)
    top, kl = p.metrics(cp.asnumpy(out @ expand(data, EMB + 288 * i, min(4096, p.VOCAB - i), 2048).T)
                        for i in range(0, p.VOCAB, 4096))
    for s, (a, b, c, d) in lost.items():
        print(f"ERREUR {s:16s} premier quart {(a / b) ** .5:.4f} dernier quart {(c / d) ** .5:.4f}")
    np.savez(DATA / f"{tag}_res_{text}.npz", names=names, top=top, kl=kl, ids=ids[past:],
             mark=np.load(DATA / f"{tag}_digits.npy")[text, past:], pages=[np.mean(pages[n] or [[0, 0]], 0) for n in names])
    print("texte", text, length, "positions", round(time.time() - start, 1), "s, memoire", cp.get_default_memory_pool().total_bytes() >> 20, "Mio")


def report(tag):
    files = [np.load(f) for f in sorted(DATA.glob(f"{tag}_res_*.npz"))]
    for m, name in enumerate(["reference", *files[0]["names"]]):
        same = [int((f["top"][m] == f["top"][0]).sum()) for f in files]
        kl = [f["kl"][m] for f in files]
        whole = sum(bool((f["top"][m][:-1] == f["ids"][1:])[f["mark"][1:] == i].all()) for f in files for i in range(1, 5))
        seen = np.mean([f["pages"][m - 1] for f in files], 0).round(3).tolist() if m else ""
        print(f"RES {name:24s} accord {sum(same):4d}/{NEW * len(files)} {same} KL {np.mean(kl):.6f} "
              f"par texte {[round(float(x.mean()), 5) for x in kl]} p95 {np.quantile(kl, .95):.4f} nombres {whole}/{4 * len(files)} pages {seen}")


if __name__ == "__main__":
    if sys.argv[2] == "bilan":
        report(sys.argv[1])
    elif sys.argv[2] == "calibre":
        from long_formats import Formats
        Formats(np.load(DATA / f"{sys.argv[1]}_ids.npy").shape[1]).prepare()
    else:
        run(sys.argv[1], int(sys.argv[2]), sys.argv[3:])
