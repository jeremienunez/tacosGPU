"""Tete de prediction publiee par PrismML : combien de mots elle devine comme le modele entier, sur les textes juges.

Usage : head.py modele longueur texte essai ...   (HYB_HEADS : tenseurs de la tete, pris dans les fichiers -MTP)
Un essai compresse le cache de la tete seule, ecrit comme pour le juge : une erreur y change les propositions, jamais la sortie.
A chaque position, la tete recoit l'etat de sortie du modele et le token suivant, et propose le mot d'apres ; il est juste
quand c'est le premier choix du modele entier, cache exact. Une seule proposition : la deuxieme demanderait un texte ecrit par
le modele. Definition : graph_mtp de qwen35.cpp, llama.cpp de PrismML."""
import json
import os
import sys
import time
from pathlib import Path
from types import SimpleNamespace

import cupy as cp
import numpy as np

os.environ["NEW"] = str(int(sys.argv[2]) - 128)          # un nombre entier de pages, questions de la fin comprises
from blocks import Layer  # noqa: E402
from exact import CHUNK, DATA, folder, opened  # noqa: E402
from formats import Formats, Plan  # noqa: E402
from judge import NEW, attention, steps  # noqa: E402
from model import rms  # noqa: E402

HOME = Path(os.environ["HYB_HEADS"])
TAIL = 128                                                # questions de la fin, comptees a part


def table(raw, kind, sizes):
    """Une table de la tete : 32 bits, Q4_0 (sorte 2) ou Q8_0 (sorte 8), par blocs de 32 poids."""
    if kind == 0:
        return cp.asarray(np.frombuffer(raw, "<f4").reshape(sizes[::-1]))
    block = cp.asarray(np.frombuffer(raw, "u1").reshape(-1, {2: 18, 8: 34}[kind]))
    scale, body = block[:, :2].copy().view("<e").astype("f"), block[:, 2:]
    if kind == 2:
        body = cp.concatenate([body & 15, body >> 4], 1).astype("f") - 8
    else:
        body = body.copy().view("i1").astype("f")
    return (body * scale).reshape(sizes[::-1])


class Head(Layer):
    """Une couche d'attention de plus, dont les tables sont dans la base ordinaire : rien n'est tourne a l'entree."""
    def __init__(self, model, tag):
        file = next(HOME.glob(f"*-{tag}-*.json"))
        self.w, self.index = {}, model.layers
        for name, sizes, kind, _ in json.loads(file.read_text())["tensors"]:
            raw = (HOME / f"{file.stem}--{name}.bin").read_bytes()
            self.w[name.split(".", 2)[2].removesuffix(".weight")] = table(raw, kind, sizes)
        known = {n: getattr(model, n) for n in ("heads", "kv", "head", "turning", "base", "eps")}
        self.m = SimpleNamespace(**known, enter=lambda x: x)

    def draft(self, tokens, states, plans, counts):
        """Etats de la tete pour des couples (token, etat du modele a la position d'avant) : cache exact, puis chaque essai."""
        eps, w = self.m.eps, self.w
        x = cp.concatenate([cp.concatenate([rms(tokens[part], w["nextn.enorm"], eps), rms(states[part], w["nextn.hnorm"], eps)], -1)
                            @ w["nextn.eh_proj"].T for part in steps(CHUNK)])
        tries = [x.copy() for _ in range(len(plans) + 1)]
        none = [cp.empty((self.m.kv, 0, self.m.head), "f")] * 2
        attention(self, tries, none, Formats("aucune-matrice", self.m.head), plans, counts)
        return [cp.concatenate([rms(x[part] + self.feed(x[part]), w["nextn.shared_head_norm"], eps) for part in steps(CHUNK)])
                for x in tries]


def choices(model, xs, rows=16384):
    """Premier choix de chaque etat, la table de sortie lue une fois."""
    xs, total = [model.enter(x) for x in xs], model.tensors[model.output][1][1]
    best, top = ([cp.full(len(x), fill, kind) for x in xs] for fill, kind in ((-cp.inf, "f"), (0, "i4")))
    for at in range(0, total, rows):
        part = model.table(model.output, slice(at, at + rows)).T
        for i, x in enumerate(xs):
            for lo in range(0, len(x), CHUNK):
                z = x[lo:lo + CHUNK] @ part
                new, place, span = z.max(-1), z.argmax(-1) + at, slice(lo, lo + CHUNK)
                top[i][span] = cp.where(new > best[i][span], place, top[i][span])
                best[i][span] = cp.maximum(new, best[i][span])
    return [cp.asnumpy(t) for t in top]


if __name__ == "__main__":
    tag, length, text, names = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]
    start, model, ids = time.time(), opened(tag), np.load(DATA / f"hyb_ids_{length}.npy")[text]
    first, plans, counts = length - 1 - NEW, [Plan(n) for n in names], [[] for _ in names]
    last = cp.asarray(np.load(folder(tag, length, text) / "last.npy"))
    tokens = cp.concatenate([model.lookup(ids[first + 1:][part]) for part in steps(CHUNK)])
    full, *guesses = choices(model, [last, *Head(model, tag).draft(tokens, last[first:-1], plans, counts)])
    np.savez(folder(tag, length, text) / "tete.npz", full=full, guesses=guesses, names=["f16", *names], ids=ids)
    right = full[:-1] == ids[1:]                          # le modele aurait ecrit ce mot du texte
    own = (right & np.concatenate([[False], right[:-1]]))[first:-TAIL]
    for m, name in enumerate(["f16", *names]):
        good = guesses[m] == full[first + 1:]
        parts = " ".join(f"{100 * p.mean():.0f}" for p in np.array_split(good[:-TAIL], 4))
        print(f"{tag} {length} texte {text} tete {name:14s} juste {100 * good[:-TAIL].mean():.1f} % (quarts {parts}) ; apres deux mots que "
              f"le modele aurait ecrits {100 * good[:-TAIL][own].mean():.1f} % sur {own.sum()} ; questions {100 * good[-TAIL:].mean():.0f} % ; "
              f"relu {100 * float(np.mean(counts[m - 1])) if m else 0:.1f} %")
    print("tete", tag, text, round(time.time() - start), "s", cp.get_default_memory_pool().total_bytes() >> 20, "Mio")
