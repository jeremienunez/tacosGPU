"""Archive : valeurs codees en residu d'une prediction faite sur des donnees deja quantifiees (boucle fermee)."""
import numpy as np
import codec
import shaping
from common import DATA
from predict import flat, unrotate

k = np.load(DATA / "calib_k.npy", mmap_mode="r")
v = np.load(DATA / "calib_v.npy", mmap_mode="r")
st = np.load(DATA / "stats.npz")
FIT = 6 * 508


def planes(x, n):
    """Code des lignes de 1024 canaux en 8 blocs de 128."""
    return codec.decode(*codec.encode(x.reshape(-1, 128), n, widths=(1.0,))).reshape(x.shape)


def quantised_keys(layer):
    x = np.array(k[layer])
    for h in range(8):
        t, inv = shaping.wush(st["ck"][layer, h], st["cq"][layer, h])
        m = st["mk"][layer, h]
        z = ((x[:, h] - m) @ t.T).reshape(-1, 128)
        x[:, h] = codec.decode(*codec.encode(z, 5, widths=(1.0,))).reshape(x[:, h].shape) @ inv.T + m
    return flat(unrotate(x), 4)


def fit(a, b, ridge=0.03):
    ma, mb = a[:FIT].mean(0), b[:FIT].mean(0)
    x = a[:FIT] - ma
    g = x.T @ x
    w = np.linalg.solve(g + ridge * np.trace(g) / len(g) * np.eye(len(g), dtype="f"), x.T @ (b[:FIT] - mb))
    return (a - ma) @ w + mb


rows = []
for layer in (3, 10, 17, 24):
    b = flat(np.array(v[layer]), 4)
    before = flat(np.array(v[layer - 1]), 4)
    held = slice(FIT, None)
    mean = b[:FIT].mean(0)
    total = ((b[held] - mean) ** 2).sum()
    err = lambda y: float(((b[held] - y[held]) ** 2).sum() / total)
    direct = {n: err(planes(b - mean, n) + mean) for n in (3, 4, 5)}
    kq = quantised_keys(layer)
    vq = planes(before - before[:FIT].mean(0), 4) + before[:FIT].mean(0)
    row = [layer, direct[4]]
    for source in (kq, np.concatenate([kq, vq], 1)):
        guess = fit(source, b)
        row += [err(guess)] + [err(guess + planes(b - guess, n)) for n in (2, 3, 4)]
    rows.append(row)
r = np.array(rows)
print("couche | direct 4 plans | depuis cles 5 plans : reste, +2, +3, +4 plans | cles + couche precedente : idem")
for x in np.concatenate([r, r.mean(0, keepdims=True)]):
    print(int(x[0]), np.round(x[1:], 4).tolist())
g = r.mean(0)
print("plans economises a erreur egale :", round(float(np.log2(g[1] / (g[5] if 0 else 1)) * 0 + 0.5 * np.log2(1 / g[2])), 2), "(cles)",
      round(float(0.5 * np.log2(1 / g[6])), 2), "(cles + couche precedente), borne haute debit")
