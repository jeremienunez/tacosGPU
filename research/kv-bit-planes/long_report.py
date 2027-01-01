"""Bilan des essais longs. Usage : long_report.py jeu positions_jugees[v] [csv]

Marges a 95 % : textes tires au hasard, puis blocs de 128 positions dans chaque texte, 4 000 tirages. Regle
de research/kv-threshold : accord d'au moins 98,5 % et perte d'au plus 0,002, marges comprises."""
import csv
import sys

import numpy as np

from common import DATA

AGREEMENT, LOSS, BLOCK, DRAWS = 0.985, 0.002, 128, 4000


def bounds(same, kl, rng):
    """Borne basse de l'accord et borne haute de la perte ; same et kl : (textes, blocs)."""
    texts, blocks = same.shape
    t = rng.integers(0, texts, (DRAWS, texts))
    b = rng.integers(0, blocks, (DRAWS, texts, blocks))
    return np.quantile(same[t[..., None], b].mean((1, 2)), .05), np.quantile(kl[t[..., None], b].mean((1, 2)), .95)


def main(tag, size):
    rows = []
    names = sorted({f.stem.split("_", 3)[3] for f in DATA.glob(f"{tag}_flow{size}_*.npz")})
    for name in names:
        files = [np.load(f) for f in sorted(DATA.glob(f"{tag}_flow{size}_?_{name}.npz"))]
        same = np.array([(f["top"] == f["best"]).reshape(-1, BLOCK).mean(1) for f in files])
        kl = np.array([f["kl"].reshape(-1, BLOCK).mean(1) for f in files])
        low, high = bounds(same, kl, np.random.default_rng(3))
        whole = sum(bool((f["top"][:-1] == f["ids"][1:])[f["mark"][1:] == i].all()) for f in files for i in range(1, 5))
        c = np.mean([f["counts"] for f in files], 0)
        verdict = "tient" if low >= AGREEMENT and high <= LOSS else "perte seule" if high <= LOSS else "non"
        rows.append((name.replace("_", "/", 1), len(files), same.size * BLOCK, round(100 * same.mean(), 2), round(100 * low, 2),
                     round(kl.mean(), 6), round(high, 6), f"{whole}/{4 * len(files)}", verdict, *np.round(c, 4).tolist()))
    rows.sort(key=lambda r: r[5])
    head = ("essai", "textes", "positions", "accord_%", "borne_basse_%", "perte", "borne_haute", "nombres", "verdict",
            "part_relue", "pages16", "pages128", "gardees_en_memoire", "absentes_par_token_et_tete")
    out = csv.writer(sys.stdout, lineterminator="\n")
    for row in (head, *rows):
        out.writerow(row)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
