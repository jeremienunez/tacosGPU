"""Prefixes compresses puis reconstruits, un fichier par codec. Usage : prepare.py k:wush4 v:page4 ..."""
import os
import sys
import time
import numpy as np
import codec
import shaping
from common import DATA, p
import tiers_math as tm

stats = np.load(DATA / "stats.npz")
SINK = 4
SET = os.environ.get("SET", "judge")
WIDTHS = (0.85, 1.0, 1.2) if SET == "judge" else (1.0,)


def spaces(side, kind, layer, h):
    m = "mk" if side == "k" else "mv"
    metric = "cq" if side == "k" else "mo"
    mean = stats[m][layer, h] if kind != "raw" else np.zeros(128, "f")
    if kind in ("diag", "wush"):
        make = shaping.diagonal if kind == "diag" else shaping.wush
        cov = stats["ck" if side == "k" else "cv"][layer, h]
        return mean, *make(cov, stats[metric][layer, h])
    return mean, np.eye(128, dtype="f"), np.eye(128, dtype="f")


def parse(spec):
    body, _, full = spec.partition("of")
    return body[:-1], int(body[-1]), int(full or 0)


def coded(x, side, kind, n, full, layer):
    """x (texte, tete, position, 128) ; renvoie la reconstruction dans l'espace d'origine."""
    y = np.empty_like(x)
    for h in range(x.shape[1]):
        mean, t, inv = spaces(side, "wush" if kind in ("page", "nest") else kind, layer, h)
        z = (x[:, h] - mean) @ t.T
        if kind == "page":                            # une echelle par canal et par page de 128 positions
            a = z.reshape(len(x), -1, 128, 128).swapaxes(-1, -2)
            b = codec.decode(*codec.encode(a.reshape(-1, 128), n, widths=WIDTHS)).reshape(a.shape)
            w = b.swapaxes(-1, -2).reshape(z.shape)
        else:
            b, s = codec.encode(z.reshape(-1, 128), n if not full else full, widths=WIDTHS)
            if kind == "nest":                        # les n premiers plans du code complet, echelles refaites
                b = b[:, :n]
                s = codec.solve(z.reshape(-1, 128), b)
            w = codec.decode(b, s).reshape(z.shape)
        y[:, h] = w @ inv.T + mean
    return y


def main():
    for name in sys.argv[1:]:
        side, spec = name.split(":")
        x = np.load(DATA / f"{SET}_{side}.npy", mmap_mode="r")[..., :-128, :]
        out, start = np.empty(x.shape, "f"), time.time()
        for layer in range(28):
            past = np.array(x[layer])
            if spec == "p6":
                out[layer] = tm.paged(past, 6, 16)
            elif spec == "p8":
                out[layer] = tm.paged(past, 8, 16)
            elif spec == "g8":
                out[layer] = p.qdq(past, 8, group=16)
            elif spec == "g4":
                out[layer] = p.qdq(past, 4, group=16)
            else:
                out[layer] = coded(past, side, *parse(spec), layer=layer)
                out[layer][..., :SINK, :] = past[..., :SINK, :].astype("e")
        err = ((out - x) ** 2).sum() / (np.asarray(x) ** 2).sum()
        np.save(DATA / f"{SET}_hat_{side}_{spec}.npy", out.astype("e") if SET == "long" else out)
        print(name, "erreur relative", round(float(err) ** .5, 4), round(time.time() - start, 1), "s", flush=True)


main()
