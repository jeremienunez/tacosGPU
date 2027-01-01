"""Vecteurs de 128 composantes en somme de n lignes Q1_0 (echelle FP16 + 128 signes)."""
import itertools
import numpy as np


def levels(scales):
    """Les 2^n niveaux de chaque vecteur, et les signes qui les donnent."""
    n = scales.shape[1]
    signs = np.array(list(itertools.product((-1, 1), repeat=n)), np.float32)
    return scales @ signs.T, signs


def assign(x, scales):
    """Signes du niveau le plus proche de chaque composante."""
    lv, signs = levels(scales)
    order = np.argsort(lv, axis=1)
    lv = np.take_along_axis(lv, order, 1)
    mid = (lv[:, 1:] + lv[:, :-1]) / 2
    rank = np.zeros(x.shape, np.int8)
    for j in range(mid.shape[1]):
        rank += x > mid[:, j:j + 1]
    pick = np.take_along_axis(order, rank.astype(np.int64), 1)
    return signs[pick].transpose(0, 2, 1)


def solve(x, b):
    """Echelles de moindres carres, arrondies en FP16."""
    n, d = b.shape[1], b.shape[2]
    gram = (b @ b.swapaxes(1, 2)).astype(np.float64) + np.eye(n) * 1e-5 * d
    rhs = (b @ x[:, :, None]).astype(np.float64)
    return np.linalg.solve(gram, rhs)[:, :, 0].astype(np.float16).astype(np.float32)


STEP = {1: 1.5958, 2: 0.9957, 3: 0.5860, 4: 0.3352, 5: 0.1881, 6: 0.1041, 7: 0.0569}


def encode(x, n, iters=3, widths=(0.85, 1.0, 1.2)):
    """Rend (signes (N, n, d), echelles (N, n)) ; garde le meilleur etat.

    Depart : grille uniforme optimale pour une loi normale, en trois largeurs."""
    x = x.astype(np.float32)
    rms = np.sqrt((x * x).mean(1, keepdims=True))
    grid = STEP[n] / 2 * 2.0 ** np.arange(n)[::-1]
    best = np.full(len(x), np.inf)
    signs = np.ones((len(x), n, x.shape[1]), np.float32)
    kept = np.zeros((len(x), n), np.float32)
    for width in widths if n > 1 else (1.0,):
        scales = (rms * grid * width).astype(np.float32)
        for _ in range(iters if n > 1 else 1):
            b = assign(x, scales)
            scales = solve(x, b)
            err = ((x - decode(b, scales)) ** 2).sum(1)
            better = err < best
            best = np.where(better, err, best)
            signs[better], kept[better] = b[better], scales[better]
    return signs, kept


def decode(signs, scales):
    return (signs * scales[:, :, None]).sum(1)


def pack(signs, scales):
    """Lignes Q1_0 : vecteur puis plan."""
    n, d = signs.shape[1:]
    bits = np.packbits(signs.reshape(-1, d) > 0, axis=1, bitorder="little")
    head = scales.reshape(-1, 1).astype("<f2").view(np.uint8).reshape(-1, 2)
    return np.concatenate([head, bits], 1)


if __name__ == "__main__":
    rng = np.random.default_rng(3)
    x = rng.standard_normal((20000, 128)).astype("f")
    for n in range(1, 7):
        b, s = encode(x, n)
        y = decode(b, s)
        print(n, "plans, erreur", round(float(((x - y) ** 2).mean()), 5))
        assert pack(b, s).shape == (20000 * n, 18)
    b, s = encode(np.zeros((3, 128), "f"), 3)
    assert not decode(b, s).any()
