"""Code emboite a niveaux inegaux : un signe, puis le rang du niveau ecrit en plans, et une seule echelle FP16 par ligne.

Les niveaux sont ceux de Lloyd et Max pour une loi normale, calcules ici sans donnees. Lire les m premiers plans, c'est
lire le signe et les m - 1 bits forts du rang. L'idee et l'essai hors modele sont de l'observateur."""
import numpy as np


def levels(n, steps=1500):
    """(limites entre niveaux, {m: niveaux lus avec m plans}) pour une valeur absolue de loi normale."""
    u = (np.arange(60_000) + 0.5) * 1e-4                     # 0 a 6 ecarts-types
    mass = np.exp(-u * u / 2)
    count, moment = (np.concatenate([[0], np.cumsum(x)]) for x in (mass, mass * u))

    def centre(edge):
        return np.diff(moment[edge]) / np.maximum(np.diff(count[edge]), 1e-30)
    size = 1 << (n - 1)
    third = np.cumsum(mass ** (1 / 3))                       # depart : densite de niveaux optimale
    cut = u[np.searchsorted(third / third[-1], np.arange(1, size) / size)]
    for _ in range(steps):
        edge = np.concatenate([[0], np.searchsorted(u, cut), [len(u)]])
        y = centre(edge)
        cut = (y[1:] + y[:-1]) / 2
    return cut.astype("f"), {m: centre(edge[:: 1 << (n - m)]).astype("f") for m in range(1, n + 1)}


TABLE = {}


def encode(x, n, xp=np):
    """x (lignes, 128) ; rend (signes, rangs, echelles)."""
    if n not in TABLE:
        TABLE[n] = levels(n)
    cut, read = TABLE[n]
    size = xp.abs(x)
    rank = xp.searchsorted(xp.asarray(cut), size / xp.sqrt((x * x).mean(-1, keepdims=True) + 1e-30))
    y = xp.asarray(read[n])[rank]
    scale = ((y * size).sum(-1, keepdims=True) / (y * y).sum(-1, keepdims=True)).astype("e").astype("f")
    return xp.where(x < 0, -1, 1).astype("f"), rank, scale


def decode(code, n, m, xp=np):
    sign, rank, scale = code
    return sign * xp.asarray(TABLE[n][1][m])[rank >> (n - m)] * scale


if __name__ == "__main__":
    import codec
    z = np.random.default_rng(0).standard_normal((800, 128)).astype("f")
    for n, known in ((3, 0.03454), (5, 0.002499), (6, 0.0006442), (7, 0.0001635)):      # Max, 1960, pour n <= 5
        code, old = encode(z, n), codec.decode(*codec.encode(z, n, widths=(1.0,)))
        lost = [float(((decode(code, n, m) - z) ** 2).sum() / (z * z).sum()) for m in range(1, n + 1)]
        before = float(((old - z) ** 2).sum() / (z * z).sum())
        print(n, [round(x, 5) for x in lost], "code precedent", round(before, 5))
        assert abs(lost[-1] / known - 1) < 0.06 and lost[-1] < before and lost == sorted(lost)[::-1]
