"""Juge des caches compresses sur un texte tres long, sur la carte graphique, en une passe.

Usage : long_judge.py jeu texte essai ...   ou   long_judge.py jeu calibre ; l'ecriture d'un essai est dans
long_read.py, le bilan dans long_report.py. A chaque couche : le prefixe exact est calcule, compresse dans
chaque format, puis lu par les NEW dernieres positions. Une page de 128 positions est lue exacte tant qu'elle
s'ecrit, compressee ensuite. Avec CHECKED=1, les pages finies viennent du calcul exact : c'est le cas d'un brouillon dont
une lecture complete verifie les tokens et refait le cache."""
import os
import sys
import time

import cupy as cp
import numpy as np

from common import DATA, p, weights
from long_read import PAGE, ROOT, Hot, Plan, choose, later, near, read, soft

CHUNK, EMB = 2048, 5953312
NEW = int(os.environ.get("NEW", PAGE))               # positions jugees, multiple d'une page
CHECKED = os.environ.get("CHECKED") == "1"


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


def compare(z):
    """Choix de chaque essai, son hesitation et sa perte KL face a la reference, qui est la premiere ligne de z."""
    top, two = cp.asnumpy(z.argmax(-1)), cp.partition(z, z.shape[-1] - 2, -1)[..., -2:]
    gap = cp.asnumpy(two[..., 1] - two[..., 0])        # ecart entre les deux premiers choix
    z -= z.max(-1, keepdims=True)
    z -= cp.log(cp.exp(z).sum(-1, keepdims=True, dtype="d")).astype("f")
    return top, gap, cp.asnumpy((cp.exp(z[:1]) * (z[:1] - z)).sum(-1, dtype="d"))


def run(tag, text, names):
    from long_formats_flow import Formats
    start, data = time.time(), weights()
    ids = np.load(DATA / f"{tag}_ids.npy")[text]
    length, past, plans = len(ids), len(ids) - NEW, [Plan(n) for n in names]
    formats = Formats(length)
    cp.random.seed(5)
    full = [cp.asarray(t) for t in p.angles(length)]
    late = [t[past:] for t in full]
    h = cp.asarray(p.expand(data, EMB, p.VOCAB, 2048, ids))
    tries = cp.repeat(h[None, past:], len(plans), 0)
    ready = DATA / f"{tag}_ref_{text}.npy"             # etats exacts de sortie, calcules une fois par texte
    if ready.exists() and not CHECKED:                                 # alors seul le prefixe exact reste a refaire
        h, full = h[:past], [t[:past] for t in full]
    wanted = [sorted({s for n in plans for s in (n.spec[i], *((n.fine[i],) if n.twice else ()), *(() if i else n.second))})
              for i in (0, 1)]
    lost, counts = {}, {n: [] for n in names}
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
        for m, plan in enumerate(plans):
            own, rows, hot = (ks[m], vs[m]), [], Hot(plan.window)
            done = (k[:, past:], v[:, past:]) if CHECKED else own

            def cached(i, spec):                       # le prefixe, puis les pages jugees deja pleines
                return cp.concatenate([made[i][spec], formats.code("kv"[i], spec, layer, done[i], 0)], 1)
            rough = [cached(i, plan.spec[i]) for i in (0, 1)]
            fine = [cached(i, plan.fine[i]) for i in (0, 1)] if plan.twice else None
            second = cached(0, plan.second[0]) if plan.middle else None
            for at in range(past - PAGE * -(-plan.window // PAGE), past, PAGE):     # memoire des tokens d'avant
                pair = q[:, at:at + PAGE].reshape(8, 2 * PAGE, 128)
                hot.warm(choose(plan, pair, rough[0][:, :at], None if second is None else second[:, :at],
                                near(pair, k[:, at:at + PAGE]))[1])
            for lo in range(0, NEW, PAGE):
                def until(pair):
                    return [x[:, :past + lo] for x in pair] if pair else None
                y, count = read(plan, qs[m][:, lo:lo + PAGE], [x[:, lo:lo + PAGE] for x in own], until(rough),
                                None if second is None else second[:, :past + lo], until(fine), hot)
                rows.append(y)
                counts[names[m]].append(count)
            tries[m] += join(cp.concatenate(rows, 1)) @ w["o"].T
        for lo in range(0, NEW, CHUNK):
            tries[:, lo:lo + CHUNK] += feed(tries[:, lo:lo + CHUNK])
        h += exact(q, k, v) @ w["o"].T
        for lo in range(0, len(h), CHUNK):
            h[lo:lo + CHUNK] += feed(h[lo:lo + CHUNK])
    if not ready.exists():
        np.save(ready, cp.asnumpy(h))
    h = cp.asarray(np.load(ready, mmap_mode="r")[past:])
    last = cp.asarray(np.frombuffer(data, "<f4", 2048, 5945120))
    out = norm(cp.concatenate([h[None], tries]), last)
    table = cp.concatenate([expand(data, EMB + 288 * i, min(4096, p.VOCAB - i), 2048) for i in range(0, p.VOCAB, 4096)])
    top, gap, kl = map(np.hstack, zip(*(compare(out[:, lo:lo + PAGE] @ table.T) for lo in range(0, NEW, PAGE))))
    for s, (a, b, c, d) in lost.items():
        print(f"ERREUR {s:16s} premier quart {(a / b) ** .5:.4f} dernier quart {(c / d) ** .5:.4f}")
    mark = np.load(DATA / f"{tag}_digits.npy")[text, past:]
    for m, name in enumerate(["reference", *names]):   # un fichier par essai : les prises du verrou se completent
        np.savez(DATA / f"{tag}_flow{NEW}{'v' * CHECKED}_{text}_{name.replace('/', '_')}.npz", top=top[m], kl=kl[m], gap=gap[m], best=top[0],
                 ids=ids[past:], mark=mark, counts=np.mean(counts[name], 0) if m else np.zeros(5))
    print("texte", text, length, "positions", round(time.time() - start, 1), "s, memoire", cp.get_default_memory_pool().total_bytes() >> 20, "Mio")


if __name__ == "__main__":
    if sys.argv[2] == "calibre":
        from long_formats_flow import Formats
        Formats(np.load(DATA / f"{sys.argv[1]}_ids.npy").shape[1]).prepare()
    else:
        run(sys.argv[1], int(sys.argv[2]), sys.argv[3:])
