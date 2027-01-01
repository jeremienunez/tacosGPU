"""L'attention recue dans le passe dit-elle ou mettre les plans ? Textes de calibrage."""
import numpy as np
from common import DATA

k = np.load(DATA / "calib_k.npy", mmap_mode="r")
q = np.load(DATA / "calib_q.npy", mmap_mode="r")
S = 384
FIRST = 4


def waterfill(w, mean, low=1, high=7):
    """Plans entiers par position, moyenne imposee, minimise somme w 4^-b (glouton exact, convexe)."""
    b = np.full(w.shape, low)
    budget = int(round(mean * w.shape[-1])) - low * w.shape[-1]
    gains = np.stack([w * (4.0 ** -j - 4.0 ** -(j + 1)) for j in range(low, high)], -1)
    flat = gains.reshape(*w.shape[:-1], -1)
    order = np.argsort(-flat, axis=-1, kind="stable")[..., :budget]
    take = np.zeros(flat.shape, bool)
    np.put_along_axis(take, order, True, -1)
    return b + take.reshape(gains.shape).sum(-1)


rows, pq, mass = [], [], []
for layer in range(0, 28, 3):
    kl, ql = np.array(k[layer]), np.array(q[layer]).reshape(8, 8, 2, 512, 128)
    z = (ql @ kl[:, :, None].swapaxes(-1, -2)) / np.sqrt(128).astype("f")
    z[..., np.triu(np.ones((512, 512), bool), 1)] = -np.inf
    a = np.exp(z - z.max(-1, keepdims=True))
    a /= a.sum(-1, keepdims=True)
    full = a[..., S:, :]
    a2 = (a ** 2).sum(2)[..., FIRST:S]
    future = a2[:, :, S:].mean(2)
    seen = np.maximum(S - np.arange(FIRST, S), 1)
    past = a2[:, :, :S].sum(2) / seen                # moyenne sur les requetes qui l'ont vue
    late = a2[:, :, S - 128:S].sum(2) / np.minimum(seen, 128)

    out = [a[..., S:, FIRST:S].sum(-1).mean()]
    for est in (future, past, late):
        for mean in (2, 3, 4):
            b = waterfill(est + 1e-12, mean)
            out.append((future * 4.0 ** -b).sum(-1).mean() / (future.sum(-1).mean() * 4.0 ** -mean))
    rank = lambda x: x.argsort(-1).argsort(-1)
    out.append(np.mean([np.corrcoef(rank(past[t, h]), rank(future[t, h]))[0, 1] for t in range(8) for h in range(8)]))
    rows.append(out)
    s = np.sort(full[..., FIRST:S], -1)[..., ::-1]
    cut = [19, 38, 76]
    e = (s ** 2).sum(-1).mean()
    pq.append([(s[..., c:] ** 2).sum(-1).mean() / e for c in cut])
    mass.append([s[..., c:].sum(-1).mean() for c in cut])
    top = np.sort(future, -1)[..., ::-1]
    out.append(top[..., :38].sum(-1).mean() / top.sum(-1).mean())
r = np.array(rows)
print("masse d'attention sur le prefixe 384 :", r[:, 0].round(2))
for i, n in enumerate(("oracle (futur)", "tout le passe", "128 dernieres requetes")):
    print(f"{n:24s} erreur restante face a uniforme, budget 2/3/4 plans :", r[:, 1 + 3 * i:4 + 3 * i].mean(0).round(3))
part = np.array(pq); print("idee C : energie p2 du prefixe hors des f % meilleures positions par requete, f=5,10,20 :", part.mean(0).round(3), "; masse hors selection :", mass and np.array(mass).mean(0).round(3))
print("correlation de rang passe/futur", r[:, 10].round(2), "part de l'energie dans 10 % des positions", r[:, 11].round(2))
