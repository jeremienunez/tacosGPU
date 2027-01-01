"""Part de V previsible, hors echantillon, selon le predicteur. Energie normalisee par token."""
import numpy as np
from common import DATA
from common import p

k = np.load(DATA / "calib_k.npy", mmap_mode="r")
v = np.load(DATA / "calib_v.npy", mmap_mode="r")
cos, sin = p.angles(512)
rng = np.random.default_rng(1)


def flat(x, skip):
    return x[:, :, skip:].transpose(0, 2, 1, 3).reshape(-1, x.shape[1] * 128)


def unrotate(x):
    a, b = np.split(x, 2, axis=-1)
    g = cos[0, 0] ** 2
    return np.concatenate([a * cos + b * sin, b * cos - a * sin], axis=-1) / g


def score(a, b, a2, b2, ridge=0.03):
    ma, mb = a.mean(0), b.mean(0)
    x = a - ma
    g = x.T @ x
    w = np.linalg.solve(g + ridge * np.trace(g) / len(g) * np.eye(len(g)), x.T @ (b - mb))
    e = ((b2 - mb - (a2 - ma) @ w) ** 2).sum(1)
    t = ((b2 - mb) ** 2).sum(1)
    return 1 - e.sum() / t.sum(), 1 - np.median(e / t)


if __name__ != "__main__":
    k = k[:0]
res = {}
for layer in range(1, len(k), 3):
    kl, vl, vp = (np.array(x) for x in (k[layer], v[layer], v[layer - 1]))
    k0 = unrotate(kl)
    for skip in (0, 4):
        f = lambda x: (flat(x[:6], skip), flat(x[6:], skip))
        (vf, vh), (kf, kh), (rf, rh), (pf, ph) = f(vl), f(k0), f(kl), f(vp)
        put = lambda n, s: res.setdefault((n, skip), []).append(s)
        put("toutes cles avant RoPE", score(kf, vf, kh, vh))
        put("toutes cles apres RoPE", score(rf, vf, rh, vh))
        put("melange temoin (cles permutees)", score(kf[rng.permutation(len(kf))], vf, kh, vh))
        own = [score(kf[:, s], vf[:, s], kh[:, s], vh[:, s]) for s in (slice(128 * h, 128 * h + 128) for h in range(8))]
        put("cle de la meme tete, avant RoPE", np.mean(own, 0))
        own = [score(rf[:, s], vf[:, s], rh[:, s], vh[:, s]) for s in (slice(128 * h, 128 * h + 128) for h in range(8))]
        put("cle de la meme tete, apres RoPE", np.mean(own, 0))
        put("valeurs de la couche precedente", score(pf, vf, ph, vh))
        put("valeurs du token precedent", score(vf[:-1], vf[1:], vh[:-1], vh[1:]))
for (n, skip), s in sorted(res.items(), key=lambda x: (x[0][1], x[0][0])):
    s = np.array(s)
    print(f"sans les {skip} premieres | {n:34s} R2 global {s[:,0].mean():6.2f} (min {s[:,0].min():5.2f}) | median par token {s[:,1].mean():6.2f}")
