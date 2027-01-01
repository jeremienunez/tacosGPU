"""Formats de cache pour les modeles hybrides, et lecture en deux passes, pour une tete de cles et de valeurs.

Un essai s'ecrit cles/valeurs, puis @z2 (relire les positions dont le score grossier depasse la moyenne de 2 ecarts-types)
ou @5 (relire les 5 % meilleures) ou @c10 (10 % choisies une seule fois pour toutes les requetes de la tete). Les requetes
qui partagent une tete lisent toutes l'union de leurs choix : c'est elle qui est lue en memoire, et comptee. Un format : p8 (groupes de 128 positions par composante), g8 (groupes de 16 composantes),
m6 (6 plans emboites apres la moyenne de page et la matrice calibree), h6 (melange de Hadamard sans calibrage a la place de
la matrice), s6 (cles seules : les 64 valeurs tournantes ont leur matrice et leur echelle a part), 2m6 (les 2 premiers plans d'un code m6), 0m6 (la moyenne de page seule) ; b a la fin : la moyenne de page du
resultat est rendue exacte ; f16 : rien."""
import re
import sys
from pathlib import Path

import cupy as cp
import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1]))
import nested  # noqa: E402
import shaping  # noqa: E402

PAGE, SINK, TURNING = 128, 4, 64


def grouped(x, bits, group):
    limit, a = (1 << (bits - 1)) - 1, x.reshape(-1, group)
    scale = (cp.abs(a).max(-1, keepdims=True) / limit).astype("e").astype("f")
    return (cp.clip(cp.rint(a / cp.where(scale == 0, 1, scale)), -limit, limit) * scale).reshape(x.shape)


def page_mean(x):
    pages = x.reshape(-1, PAGE, x.shape[-1])
    return cp.broadcast_to(pages.mean(1, keepdims=True).astype("e").astype("f"), pages.shape).reshape(x.shape)


class Formats:
    def __init__(self, file, d):
        self.ready = np.load(file) if Path(file).exists() else None
        rng = np.random.default_rng(11)
        mix = shaping._hadamard(d) * rng.choice([-1.0, 1.0], d)
        self.mix = cp.asarray(mix, "f"), cp.asarray(mix.T, "f")
        self.last = {}

    def code(self, side, spec, layer, head, x):
        """x (positions, d), un nombre entier de pages ; rend la reconstruction."""
        if spec == "f16":
            return x
        if spec[0] in "pg":
            bits = int(spec[1:])
            return grouped(x.reshape(-1, PAGE, x.shape[-1]).swapaxes(1, 2), bits, PAGE).reshape(-1, x.shape[-1], PAGE).swapaxes(1, 2).reshape(x.shape) \
                if spec[0] == "p" else grouped(x, bits, 16)
        few, kind, full, exact = re.fullmatch(r"(\d?)([mhs])(\d)(b?)", spec).groups()
        mean, full, few = page_mean(x), int(full), int(few or full)
        if not few:
            y = mean.copy()
        else:
            t, back = (cp.asarray(self.ready[f"{'s' if kind == 's' else side}{layer}{end}"][head]) for end in ("", "i")) if kind != "h" else self.mix
            cuts = (slice(0, TURNING), slice(TURNING, None)) if kind == "s" else (slice(None),)
            key = side, kind, full, layer, head, id(x)
            if self.last.get(side, (None,))[0] != key:         # un code complet sert a tous ses prefixes ; x reste tenu, son id aussi
                self.last[side] = key, [nested.encode(((x - mean) @ t.T)[:, c], full, cp) for c in cuts], x
            y = cp.concatenate([nested.decode(z, full, few, cp) for z in self.last[side][1]], -1) @ back.T + mean
        if exact:
            y += page_mean(x - y)
        y[:SINK] = x[:SINK]
        return y


class Plan:
    def __init__(self, name):
        m = re.fullmatch(r"([^@/]+)/([^@]+?)(?:@([zc]?)([\d.]+))?", name)
        self.name, self.spec, self.rule, self.value = name, (m[1], m[2]), m[3], float(m[4] or 0)
        self.fine = tuple(re.sub(r"^\d(?=[mhs])|b$", "", s) for s in self.spec) if m[4] else None


def soft(z):
    z -= z.max(-1, keepdims=True)
    cp.exp(z, out=z)
    z /= z.sum(-1, keepdims=True)
    return z


MASK = cp.triu(cp.full((PAGE, PAGE), -cp.inf, "f"), 1)


def read(plan, q, new, rough, fine):
    """Une page de requetes (tetes * 128, d) sur un passe compresse et sa propre page exacte ; (sortie, part relue)."""
    root, past, heads = np.float32(q.shape[-1] ** -0.5), len(rough[0]), len(q) // PAGE
    fine = fine if past else None                              # premiere page : rien a relire
    recent = (q @ new[0].T) * root + cp.tile(MASK, (heads, 1))
    old, share = (q @ rough[0].T) * root, 0.0
    if fine:
        rank = old
        if plan.rule:                                          # ecarts-types au-dessus de la moyenne
            rank = (old - old.mean(-1, keepdims=True)) / old.std(-1, keepdims=True)
        if plan.rule == "c":
            rank = rank.reshape(heads, PAGE, past).max(0)
        if plan.rule == "z":
            pick = rank >= plan.value
        else:
            keep = max(1, int(round(plan.value / 100 * past)))
            pick = rank >= cp.partition(rank, past - keep, -1)[:, past - keep:past - keep + 1]
        pick = pick if plan.rule == "c" else pick.reshape(heads, PAGE, past).any(0)
        share, pick = float(pick.mean()), cp.tile(pick, (heads, 1))
        old = cp.where(pick, (q @ fine[0].T) * root, old)
    a = soft(cp.concatenate([old, recent], -1))
    y = a[:, :past] @ rough[1] + a[:, past:] @ new[1]
    if fine:
        y += (a[:, :past] * pick) @ (fine[1] - rough[1])
    return y, share
