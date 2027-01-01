"""Juge des caches compresses d'un modele hybride, couche par couche, sur la carte graphique.

Usage : judge.py modele longueur texte essai ...      Reglage NEW : positions jugees, a la fin du texte.
Le passe vient de la passe exacte (exact.py). Une page de 128 positions est lue exacte tant qu'elle s'ecrit, compressee
ensuite, et tous les tokens suivants lisent la page compressee ; la memoire des couches recurrentes suit l'essai, erreurs
comprises. Avec CHECKED=1, chaque page repart du calcul exact, cache et memoires : c'est le cas d'un brouillon verifie.
Avec STATE=1, seules les memoires recurrentes en repartent : l'ecart avec l'essai libre est ce qu'elles accumulent."""
import os
import sys
import time

import cupy as cp
import numpy as np

from blocks import Layer, attend
from exact import CHUNK, DATA, folder, half, opened
from formats import PAGE, Formats, Plan, read
from model import rms

NEW, CHECKED = int(os.environ.get("NEW", 4096)), os.environ.get("CHECKED") == "1"
STATE = CHECKED or os.environ.get("STATE") == "1"
MODE = f"{NEW}{'v' if CHECKED else 's' if STATE else ''}"


def steps(size):
    return [slice(lo, min(lo + size, NEW)) for lo in range(0, NEW, size)]


def recurrent(layer, tries, state):
    """Avance chaque essai ; en mode verifie, chaque page repart de la memoire exacte."""
    kept = [{n: x.copy() for n, x in state.items()} for _ in tries]
    for part in steps(PAGE if STATE else CHUNK):
        start = {n: x.copy() for n, x in kept[0].items()}
        for m, x in enumerate(tries):
            if STATE and m:
                kept[m] = {n: y.copy() for n, y in start.items()}
            x[part] += layer.recur(x[part], kept[m])


def attention(layer, tries, past, formats, plans, counts):
    """past : cles et valeurs exactes du debut. Le premier essai est la reference : rien n'y est compresse."""
    m, first, share, truth = layer.m, past[0].shape[1], layer.m.heads // layer.m.kv, None
    for i, x in enumerate(tries):
        made = [layer.project(x[part], first + part.start) for part in steps(CHUNK)]
        q, k, v = (cp.concatenate([row[j] for row in made], 1) for j in (0, 2, 3))
        gate, k, v, out = cp.concatenate([row[1] for row in made]), half(k), half(v), cp.empty_like(q)
        truth = (k, v) if i == 0 else truth
        for g in range(m.kv):                             # un groupe a la fois : au contexte entier, tout le cache ne tient pas deux fois
            rows = slice(share * g, share * (g + 1))
            whole = [cp.concatenate([a[g].astype("f"), b[g]]) for a, b in zip(past, truth if CHECKED else (k, v))]
            if i == 0:
                for part in steps(512):
                    out[rows, part] = attend(q[rows, part], *(x[None, :first + part.stop] for x in whole), first + part.start)
                continue
            plan = plans[i - 1]
            rough, fine = ([formats.code("kv"[j], spec[j], layer.index, g, whole[j]) for j in (0, 1)] if spec else None
                           for spec in (plan.spec, plan.fine))
            for part in steps(PAGE):
                end = first + part.start
                y, seen = read(plan, q[rows, part].reshape(-1, m.head), (k[g, part], v[g, part]), [x[:end] for x in rough],
                               fine and [x[:end] for x in fine])
                out[rows, part] = y.reshape(share, PAGE, m.head)
                counts[i - 1].append(seen)
        for part in steps(CHUNK):
            x[part] += layer.leave(out[:, part], gate[part])


def compare(model, last, rows=16384):
    """Premier choix, avance sur le deuxieme et perte KL de chaque essai, la table de sortie lue une seule fois."""
    xs, total = [model.enter(x) for x in last], model.tensors[model.output][1][1]
    best = cp.full((len(xs), NEW, 2), -cp.inf, "f")
    top, mass, gap = cp.zeros((len(xs), NEW), "i4"), cp.zeros((len(xs), NEW), "d"), cp.zeros((len(xs), NEW), "d")
    shift = None
    for at in range(0, total, rows):
        table, size = model.table(model.output, slice(at, at + rows)), 1024
        for part in steps(size):
            z = cp.stack([x[part] @ table.T for x in xs])
            if at == 0:
                shift = cp.empty((NEW, 1), "f") if shift is None else shift
                shift[part] = z[0].max(-1, keepdims=True)
            two = cp.partition(z, z.shape[-1] - 2, -1)[..., -2:]
            place = z.argmax(-1)
            top[:, part] = cp.where(two[..., 1] > best[:, part, 1], place + at, top[:, part])
            best[:, part] = cp.sort(cp.concatenate([best[:, part], two], -1), -1)[..., 2:]
            e = cp.exp(z - shift[part])
            mass[:, part] += e.sum(-1, dtype="d")
            gap[:, part] += (e[:1] * (z[:1] - z)).sum(-1, dtype="d")
    kl = gap / mass[:1] - cp.log(mass[:1]) + cp.log(mass)
    return [cp.asnumpy(x) for x in (top, best[..., 1] - best[..., 0], kl)]


def run(tag, length, text, names):
    start, model, home = time.time(), opened(tag), folder(tag, length, text)
    ids, first, plans = np.load(DATA / f"hyb_ids_{length}.npy")[text], length - NEW, [Plan(n) for n in names]
    formats, counts = Formats(DATA / f"hyb_matrices_{tag}.npz", model.head), [[] for _ in plans]
    h = cp.concatenate([model.lookup(ids[first:][part]) for part in steps(CHUNK)])
    tries = [h.copy() for _ in range(len(plans) + 1)]
    for index in range(model.layers):
        layer = Layer(model, index)
        if layer.attends:
            past = [cp.asarray(np.load(home / f"{n}{index}.npy", mmap_mode="r")[:, :first]) for n in "kv"]
            attention(layer, tries, past, formats, plans, counts)
            del past
            formats.last.clear()
        elif first:
            recurrent(layer, tries, {n: cp.asarray(x) for n, x in np.load(home / f"state{index}_{NEW}.npz").items()})
        else:
            recurrent(layer, tries, layer.fresh())
        for x in tries:
            for part in steps(CHUNK):
                x[part] += layer.feed(x[part])
        del layer
        cp.get_default_memory_pool().free_all_blocks()
    gain = model.table("output_norm.weight")
    last = [rms(x, gain, model.eps) for x in tries]
    known = cp.asarray(np.load(home / "last.npy", mmap_mode="r")[first:])
    print("reference refaite, ecart a la passe exacte", f"{float(cp.linalg.norm(last[0] - known) / cp.linalg.norm(known)):.2e}")
    top, lead, kl = compare(model, last)
    mark = np.load(DATA / f"hyb_digits_{length}.npy")[text, first:]
    nxt = ids[first + 1:]
    for m, name in enumerate(["f16", *names]):
        share = float(np.mean(counts[m - 1])) if m else 0.0
        np.savez(home / f"juge_{MODE}_{name.replace('/', '_')}.npz", top=top[m], lead=lead[m], kl=kl[m], best=top[0],
                 ids=ids[first:], mark=mark, share=share)
        print(f"{tag} {length} texte {text} {name:22s} accord {100 * (top[m] == top[0]).mean():6.2f} %  perte {kl[m].mean():.5f}  relu "
              f"{100 * share:5.2f} %  bon mot suivant {100 * (top[m][:-1] == nxt).mean():.2f} %  chiffres {(top[m][:-1] == nxt)[mark[1:] > 0].sum()}/{(mark > 0).sum()}")
    print("juge", tag, text, MODE, "positions", round(time.time() - start), "s", cp.get_default_memory_pool().total_bytes() >> 20, "Mio")


if __name__ == "__main__":
    run(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:])
