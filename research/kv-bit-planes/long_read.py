"""Lecture en deux passes d'un cache tres long, sur la carte graphique : quoi relire, et avec quels plans.

Un essai s'ecrit cles/valeurs, puis :  @5 relit 5 % des positions ; @m6 relit celles dont le score grossier
est a moins de 6 du meilleur ; @u2 celles dont la probabilite grossiere depasse 2 fois la moyenne, 1 / positions ;
@s5 relit environ 5 %, la limite etant lue sur une position sur 16 ; @z1.5 celles dont le score depasse la moyenne
de 1,5 ecart-type ; +25 ajoute un deuxieme plan sur 25 % des positions avant de choisir ; ~64 ne
garde en memoire que les plans fins choisis pendant les 64 derniers tokens ; h choisit au hasard."""
import re

import cupy as cp
import numpy as np

PAGE, ROOT = 128, np.float32(128 ** -0.5)


class Plan:
    def __init__(self, name):
        m = re.fullmatch(r"([^@/]+)/([^@]+?)(?:@([musz]?)([\d.]+)(?:\+(\d+))?(?:~(\d+))?(h?))?", name)
        self.name, self.spec = name, (m[1], m[2])
        value = float(m[4] or 0)
        self.rule, self.value = m[3], value
        self.middle = float(m[5]) / 100 if m[5] else None
        self.window = int(m[6]) if m[6] else 0
        self.chance, self.twice = bool(m[7]), bool(m[4])
        self.fine = tuple(re.sub(r"\dof(\d)b?", r"\1", s) for s in self.spec)
        self.second = (re.sub(r"\dof", "2of", m[1]),) if self.middle else ()


def soft(z):
    z -= z.max(-1, keepdims=True)
    z = cp.exp(z, out=z)
    z /= z.sum(-1, keepdims=True)
    return z


def later(n):
    return cp.triu(cp.full((n, n), -cp.inf, "f"), 1)


def best(rule, part):
    """Masque des `part` meilleures positions de chaque ligne."""
    n = rule.shape[-1]
    keep = max(1, int(round(part * n)))
    return rule >= cp.partition(rule, n - keep, -1)[..., n - keep:n - keep + 1]


def near(pair, keys):
    """Scores des positions de la page en cours, lues exactes ; chaque token ne voit que les precedentes."""
    return (pair @ keys.swapaxes(-1, -2)) * ROOT + cp.tile(later(PAGE), (2, 1))


def choose(plan, pair, rough, second, recent):
    """Scores de la premiere passe et positions a relire. `recent` : scores des positions exactes."""
    old = (pair @ rough.swapaxes(-1, -2)) * ROOT
    if plan.middle:
        old = cp.where(best(old, plan.middle), (pair @ second.swapaxes(-1, -2)) * ROOT, old)
    if plan.chance:
        return old, best(cp.random.random(old.shape, "f"), plan.value / 100)
    if plan.rule == "s":
        some = old[..., 7::16]
        keep = max(1, int(round(plan.value / 100 * some.shape[-1])))
        return old, old >= cp.partition(some, some.shape[-1] - keep, -1)[..., -keep:][..., :1]
    if plan.rule == "z":
        return old, old >= old.mean(-1, keepdims=True) + plan.value * old.std(-1, keepdims=True)
    if plan.rule == "":
        return old, best(old, plan.value / 100)
    top = cp.maximum(old.max(-1, keepdims=True), recent.max(-1, keepdims=True))
    if plan.rule == "m":
        return old, old >= top - plan.value
    mass = cp.exp(old - top).sum(-1, keepdims=True) + cp.exp(recent - top).sum(-1, keepdims=True)
    return old, old >= top + cp.log(mass * plan.value / old.shape[-1])


class Hot:
    """Les plans fins presents en memoire : ceux choisis par l'une des deux tetes pendant les derniers tokens."""
    def __init__(self, window):
        self.window, self.past = window, None

    def warm(self, pick):
        """pick (8, 2 * lignes, positions) ; garde les dernieres lignes."""
        either = pick.reshape(8, 2, -1, pick.shape[-1]).any(1)
        if self.past is not None:
            wide = cp.zeros((8, self.past.shape[1], pick.shape[-1]), bool)
            wide[..., :self.past.shape[-1]] = self.past
            either = cp.concatenate([wide, either], 1)
        self.past = either[:, -self.window:]
        return either

    def present(self, pick):
        """Masque des choix deja en memoire, part des positions gardees, absents par token et par tete."""
        rows = pick.shape[1] // 2
        seen = cp.cumsum(self.warm(pick), 1, dtype="i2")
        before = seen[:, -rows - 1:-1]
        start = seen.shape[1] - rows - 1 - self.window
        gone = seen[:, max(start, 0):start + rows] if start + rows > 0 else seen[:, :0]
        here = before.copy()
        here[:, rows - gone.shape[1]:] -= gone
        here = here > 0
        want = pick.reshape(8, 2, rows, -1)
        lost = (want.any(1) & ~here).sum(-1).mean()
        return (want & here[:, None]).reshape(pick.shape), float(here.mean()), float(lost)


def read(plan, q, new, rough, second, fine, hot):
    """Attention des 128 positions d'une page sur un passe compresse ; rend la sortie et cinq comptes :
    part relue, pages de 16 et de 128 touchees, part des positions gardee en memoire, absents par token."""
    pair, past = q.reshape(8, 2 * PAGE, 128), rough[0].shape[1]
    recent = near(pair, new[0])
    count = [0.0] * 5
    if plan.twice:
        old, pick = choose(plan, pair, rough[0], second, recent)
        count[0] = float(pick.mean())
        count[1:3] = [float(pick.reshape(8, 2 * PAGE, -1, w).any(-1).mean()) for w in (16, 128)]
        if plan.window:
            pick, count[3], count[4] = hot.present(pick)
        old = cp.where(pick, (pair @ fine[0].swapaxes(-1, -2)) * ROOT, old)
    else:
        old = (pair @ rough[0].swapaxes(-1, -2)) * ROOT
    a = soft(cp.concatenate([old, recent], -1))
    y = a[..., :past] @ rough[1] + a[..., past:] @ new[1]
    if plan.twice:
        y += (a[..., :past] * pick) @ (fine[1] - rough[1])
    return y.reshape(16, PAGE, 128), count


if __name__ == "__main__":
    # Places chaudes contre un calcul direct, sur de petits tableaux tires au hasard.
    cp.random.seed(1)
    for window in (1, 5, 64, 200):
        hot, rows, kept = Hot(window), [], []
        for step in range(4):
            pick = cp.random.random((8, 2 * PAGE, 256 + 128 * step)) < 0.01
            if not step:
                hot.warm(pick)
            else:
                kept.append(hot.present(pick)[0])
            rows.append(pick)
        wide = cp.zeros((8, 2, 4 * PAGE, 640), bool)
        for step, pick in enumerate(rows):
            wide[:, :, step * PAGE:(step + 1) * PAGE, :pick.shape[-1]] = pick.reshape(8, 2, PAGE, -1)
        for step in range(1, 4):
            for row in (0, 1, 63, 127):
                t, n = step * PAGE + row, rows[step].shape[-1]
                known = wide[:, :, max(0, t - window):t, :n].any((1, 2))
                direct = wide[:, :, t, :n] & known[:, None]
                assert (kept[step - 1].reshape(8, 2, PAGE, n)[:, :, row] == direct).all(), (window, step, row)
    # Seuil contre un calcul direct : la probabilite de chaque position, positions exactes comprises.
    pair, rough, new = (cp.random.standard_normal((8, n, 128), "f") for n in (2 * PAGE, 384, PAGE))
    old, pick = choose(Plan("wide2of6/short0of5@u2"), pair, rough, None, near(pair, new))
    chance = soft(cp.concatenate([old, near(pair, new)], -1))[..., :384]
    assert (pick == (chance >= 2 / 384)).mean() > 0.9999 and int(pick.sum(-1).max()) <= 192 and pick.any()
    share = choose(Plan("wide1of6/short0of5@s10"), pair, cp.random.standard_normal((8, 32000, 128), "f"), None, None)[1]
    assert abs(float(share.mean()) - 0.1) < 0.01
    assert Plan("wide2of6b/short2of5b@s10").fine == ("wide6", "short5")
    assert Plan("wide1of6e/short2of5be@z2").fine == ("wide6e", "short5e")
    assert Plan("wide1of6/short1of5@5+25~64").second == ("wide2of6",) and not Plan("p6/g4").twice
    print("lecture : places chaudes et ecriture des essais verifiees")
