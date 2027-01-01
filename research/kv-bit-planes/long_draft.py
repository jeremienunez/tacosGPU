"""Brouillon puis verification : octets lus par token produit, rejoues sur les positions jugees. Aucune vitesse mesuree.

Usage : long_draft.py jeu positions_jugees[v] longueur. Le brouillon ecrit des tokens non montres ; une lecture complete les
verifie tous d'un coup, garde le debut juste, corrige le premier faux et refait leur cache. La sortie est celle du juge.
Deux regles : verifier tous les g tokens, ou des que l'ecart entre les deux premiers choix passe sous une limite."""
import csv
import re
import sys

import numpy as np

import budget
from common import DATA


def replay(good, unsure, most):
    """(pas de brouillon, verifications) pour produire tous les tokens. unsure : verifier apres ce token."""
    drafts = checks = at = 0
    while at < len(good):
        end = at
        while end < len(good) and end - at < most:
            end += 1
            if unsure[end - 1]:
                break
        wrong = np.flatnonzero(~good[at:end])
        drafts, checks = drafts + end - at, checks + 1
        at = at + int(wrong[0]) + 1 if len(wrong) else end + 1       # tout juste : le juge donne aussi le suivant
    return drafts, checks


def main(tag, size, length):
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(("brouillon", "textes", "accord_%", "part_relue", "juge", "regle", "reglage", "tokens_par_verification",
                  "lu_par_token_Mio", "face_au_juge_seul", "face_au_Q8"))
    for name in sorted({f.stem.split("_", 3)[3] for f in DATA.glob(f"{tag}_flow{size}_*@*.npz")}):
        files = [np.load(f) for f in sorted(DATA.glob(f"{tag}_flow{size}_?_{name}.npz"))]
        if "gap" not in files[0]:
            continue
        good, gap = (np.concatenate(x) for x in zip(*((f["top"] == f["best"], f["gap"]) for f in files)))
        k, v = (int(n) for n in re.findall(r"(\d)of", name))
        part = float(np.mean([f["counts"][0] for f in files]))
        base = budget.WEIGHTS + budget.flat(length, 9)[1]
        for judge, full in (("6/5", (6, 5)), ("7/6", (7, 6))):
            step = budget.WEIGHTS + budget.planes(length, (k, full[0]), (v, full[1]), part)[1]
            check = budget.WEIGHTS + budget.planes(length, (full[0],) * 2, (full[1],) * 2, 0)[1]
            trials = [("fixe", g, *replay(good, np.zeros(len(good), bool), g)) for g in (2, 4, 6, 8, 12, 16, 24)]
            trials += [("hesitation", limit, *replay(good, gap < limit, 32)) for limit in (.1, .2, .3, .5, .75, 1, 1.5)]
            for rule in ("fixe", "hesitation"):
                cost, _, setting, checks = min((((d * step + c * check) / len(good)), r, s, c) for r, s, d, c in trials if r == rule)
                out.writerow((name.replace("_", "/", 1), len(files), round(100 * good.mean(), 2), round(part, 4), judge, rule, setting,
                              round(len(good) / checks, 1), round(cost / 2**20), round(check / cost, 2), round(base / cost, 2)))


if __name__ == "__main__":
    good = np.array([1, 1, 0, 1, 1, 1, 1, 1], bool)
    assert replay(good, np.zeros(8, bool), 2) == (6, 3)        # deux fois 2 justes + 1 offert, puis 2 justes
    assert replay(good, np.zeros(8, bool), 4) == (8, 2) and replay(~good[2:3], np.zeros(1, bool), 4) == (1, 1)
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]))
