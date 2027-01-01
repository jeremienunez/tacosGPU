"""Une passe F32. 'judge' garde K, V et l'etat final ; 'calib' garde K, V, Q."""
import sys
import time
import numpy as np
from common import CALIB, CALIB_COMMIT, DATA, SPLIT, judged, p, tokens, weights

start, part = time.time(), sys.argv[1]
data = weights()
if part == "judge":
    ids = judged(data)
elif part == "calib":
    ids = tokens(data, CALIB, commit=CALIB_COMMIT)
else:
    ids = np.load(DATA / f"{part}_ids.npy")
pick = slice(*map(int, sys.argv[2].split(":"))) if len(sys.argv) > 2 else slice(None)
ids, tag = ids[pick], f"{part}{sys.argv[2].replace(':', '_') if len(sys.argv) > 2 else ''}"
store = {"k": [], "v": [], "q": []}
inner = p.attention


def cache(x, key):
    store["k" if key else "v"].append(x[0].copy())
    return x


def attention(q, k, v):
    store["q"].append(q[0].copy() if part == "calib" else q[0, :0])
    return inner(q, k, v)


p.cache, p.attention, p.MODES = cache, attention, ("f32",)
h = p.trunk(data, ids)[0]
for name in store:
    np.save(DATA / f"{tag}_{name}.npy", np.stack(store[name]))
np.save(DATA / f"{tag}_h.npy", h[:, -128:])
np.save(DATA / f"{tag}_ids.npy", ids)
print(part, np.stack(store["k"]).shape, round(time.time() - start, 1), "s")
