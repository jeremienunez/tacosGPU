"""Cles et pages de valeurs reelles, lues par le noyau des poids du moteur."""
import subprocess, sys
from pathlib import Path
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import codec, shaping
from common import DATA
here = Path(".").resolve()
st = np.load(DATA / "stats.npz")
L, H, T = 13, 3, 384


def engine(rows, x):
    (here / "r.bin").write_bytes(rows.tobytes())
    (here / "x.bin").write_bytes(x.astype("<f4").tobytes())
    subprocess.run([here / "read", "r.bin", "x.bin", "y.bin"], check=True)
    return np.fromfile("y.bin", "<f4").reshape(len(x), -1)


k = np.array(np.load(DATA / "judge_k.npy", mmap_mode="r")[L, 0, H, :T])
v = np.array(np.load(DATA / "judge_v.npy", mmap_mode="r")[L, 0, H, :T])
q = np.array(np.load(DATA / "judge_q.npy", mmap_mode="r")[L, 0, 2 * H, T:T + 64])
t, inv = shaping.wush(st["ck"][L, H], st["cq"][L, H])
b, s = codec.encode((k - st["mk"][L, H]) @ t.T, 5)
rows = codec.pack(b, s)
turned = q @ inv
y = engine(rows, turned).reshape(64, T, 5).sum(-1) + (q @ st["mk"][L, H])[:, None]
ref = q @ (codec.decode(b, s) @ inv.T + st["mk"][L, H]).T
print("cles :", rows.shape, rows.nbytes, "octets ; F32", k.nbytes, "; ecart max score/sqrt(128)", np.abs(y - ref).max() / 128 ** .5,
      "; amplitude", np.abs(ref).max() / 128 ** .5)
z = (k @ q.T).T / 128 ** .5
a = np.exp(z - z.max(1, keepdims=True)); a /= a.sum(1, keepdims=True)
# Valeurs : echelle par token repliee dans les probabilites, lignes = canal x page de 128 positions
bv, sv = codec.encode(v, 4)
total = np.zeros((64, 128), "f")
for page in range(T // 128):
    cut = slice(128 * page, 128 * page + 128)
    for j in range(4):
        rows = codec.pack(bv[cut, j].T[:, None, :], np.ones((128, 1), "f"))
        total += engine(rows, a[:, cut] * sv[cut, j])
ref = a @ codec.decode(bv, sv)
print("valeurs : ecart max", np.abs(total - ref).max(), "; amplitude", np.abs(ref).max())
