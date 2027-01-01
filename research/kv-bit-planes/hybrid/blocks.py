"""Les deux sortes de couches d'un modele hybride, sur la carte graphique, morceau de texte par morceau de texte."""
import cupy as cp
import numpy as np

from model import rms

# Une memoire M (S x S) par tete : ses colonnes sont independantes quand la cle, la requete et l'ecart sont connus.
# Un fil suit une colonne sur tout le morceau. L'ecriture d'un token est rattrapee dans la boucle du token suivant.
RECURRENCE = cp.RawKernel(r"""
extern "C" __global__ void recurrence(const float* q, const float* k, const float* v, const float* beta, const float* decay,
                                      float* memory, float* out, int tokens, int key_heads, int value_heads) {
    int id = blockIdx.x * blockDim.x + threadIdx.x, head = id / SIZE, column = id % SIZE;
    if (head >= value_heads) return;
    float m[SIZE], error = 0.f;
    float* mine = memory + (size_t)id * SIZE;
    for (int i = 0; i < SIZE; ++i) m[i] = mine[i];
    const float* before = k;
    for (int t = 0; t < tokens; ++t) {
        size_t at = ((size_t)t * key_heads + head % key_heads) * SIZE, line = (size_t)t * value_heads + head;
        const float *kt = k + at, *qt = q + at;
        float d = decay[line], found = 0.f, seen = 0.f, both = 0.f;
        for (int i = 0; i < SIZE; ++i) {
            float x = (m[i] + before[i] * error) * d, a = kt[i], b = qt[i];
            m[i] = x; found += x * a; seen += x * b; both += a * b;
        }
        error = beta[line] * (v[line * SIZE + column] - found);
        out[line * SIZE + column] = seen + error * both;
        before = kt;
    }
    for (int i = 0; i < SIZE; ++i) mine[i] = m[i] + before[i] * error;
}""", "recurrence", options=("-DSIZE=128",))


def silu(x):
    return x / (1 + cp.exp(-x))


def sigmoid(x):
    return 1 / (1 + cp.exp(-x))


def unit(x, eps):
    return x / cp.maximum(cp.sqrt((x * x).sum(-1, keepdims=True)), eps)


class Layer:
    """Une couche et ses tables ; `state` est la memoire recurrente, {"line": 3 lignes, "memory": matrices}."""
    def __init__(self, model, index):
        self.m, self.index, self.attends = model, index, model.attends(index)
        names = ["attn_norm.weight", "post_attention_norm.weight", "ffn_gate.weight", "ffn_up.weight", "ffn_down.weight"]
        names += (["attn_q.weight", "attn_k.weight", "attn_v.weight", "attn_output.weight", "attn_q_norm.weight", "attn_k_norm.weight"]
                  if self.attends else ["attn_qkv.weight", "attn_gate.weight", "ssm_out.weight", "ssm_conv1d.weight",
                                        "ssm_beta.weight", "ssm_alpha.weight", "ssm_dt.bias", "ssm_a", "ssm_norm.weight"])
        self.w = {name.removesuffix(".weight"): model.table(f"blk.{index}.{name}") for name in names}

    def fresh(self):
        m = self.m
        return {"line": cp.zeros((3, (2 * m.key_heads + m.value_heads) * m.size), "f"),
                "memory": cp.zeros((m.value_heads, m.size, m.size), "f")}

    def enter(self, h):
        return rms(h, self.w["attn_norm"], self.m.eps)

    def feed(self, h):
        x = self.m.enter(rms(h, self.w["post_attention_norm"], self.m.eps))
        return self.m.enter(silu(x @ self.w["ffn_gate"].T) * (x @ self.w["ffn_up"].T)) @ self.w["ffn_down"].T

    def recur(self, h, state):
        """Sortie du melangeur pour un morceau (T, largeur) ; `state` est avance sur place."""
        m, w, a = self.m, self.w, self.enter(h)
        count, nk, nv, size, x = len(a), m.key_heads, m.value_heads, m.size, m.enter(a)
        line = cp.concatenate([state["line"], x @ w["attn_qkv"].T])
        conv = silu(sum(line[i:i + count] * w["ssm_conv1d"][:, i] for i in range(4)))
        state["line"] = line[count:].copy()
        q, k = (unit(conv[:, size * nk * i:size * nk * (i + 1)].reshape(count, nk, size), m.eps) for i in (0, 1))
        v = conv[:, 2 * nk * size:]
        beta = sigmoid(a @ w["ssm_beta"].T)
        z = a @ w["ssm_alpha"].T + w["ssm_dt.bias"]
        decay = cp.exp(w["ssm_a"] * cp.where(z > 20, z, cp.log1p(cp.exp(cp.minimum(z, 20)))))
        out = cp.empty((count, nv, size), "f")
        q, k, v, beta, decay = (cp.ascontiguousarray(t) for t in (q, k, v, beta, decay))
        RECURRENCE(((nv * size + 63) // 64,), (64,), (q, k, v, beta, decay, state["memory"], out, np.int32(count), np.int32(nk), np.int32(nv)))
        out = rms(out / np.float32(size ** 0.5), w["ssm_norm"], m.eps).reshape(count, -1) * silu(x @ w["attn_gate"].T)
        if m.grouped and nv > nk:
            out = out.reshape(count, nv // nk, nk, size).swapaxes(1, 2).reshape(count, -1)
        return m.enter(out) @ w["ssm_out"].T

    def turn(self, x, first):
        """Tourne les premieres valeurs de x (T, tetes, d) selon la position."""
        half = self.m.turning // 2
        speed = self.m.base ** (-np.arange(half) / half)
        angle = np.arange(first, first + len(x))[:, None] * speed
        c, s = (cp.asarray(f(angle), "f")[:, None] for f in (np.cos, np.sin))
        a, b = x[..., :half], x[..., half:2 * half]
        return cp.concatenate([a * c - b * s, a * s + b * c, x[..., 2 * half:]], -1)

    def project(self, h, first):
        """Requetes, porte, cles et valeurs d'un morceau qui commence a la position `first` : (tetes, T, d)."""
        m, w, count = self.m, self.w, len(h)
        x = m.enter(self.enter(h))
        both = (x @ w["attn_q"].T).reshape(count, m.heads, 2, m.head)
        q = self.turn(rms(both[:, :, 0], w["attn_q_norm"], m.eps), first)
        k = self.turn(rms((x @ w["attn_k"].T).reshape(count, m.kv, m.head), w["attn_k_norm"], m.eps), first)
        v = (x @ w["attn_v"].T).reshape(count, m.kv, m.head)
        return q.swapaxes(0, 1), both[:, :, 1], k.swapaxes(0, 1), v.swapaxes(0, 1)

    def leave(self, seen, gate):
        """Porte et sortie ; seen (tetes, T, d), gate (T, tetes, d)."""
        return self.m.enter((seen.swapaxes(0, 1) * sigmoid(gate)).reshape(len(gate), -1)) @ self.w["attn_output"].T


def attend(q, k, v, first):
    """Attention exacte d'un morceau qui commence a `first` ; k et v (tetes KV, positions, d) vont jusqu'a sa fin."""
    count, share, out = q.shape[1], len(q) // len(k), cp.empty_like(q)
    mask = cp.triu(cp.full((count, count), -cp.inf, "f"), 1)
    for g in range(len(k)):
        z = q[share * g:share * (g + 1)].reshape(-1, q.shape[-1]) @ k[g].T
        z *= np.float32(q.shape[-1] ** -0.5)
        z.reshape(share, count, -1)[..., first:] += mask
        z -= z.max(-1, keepdims=True)
        cp.exp(z, out=z)
        z /= z.sum(-1, keepdims=True)
        out[share * g:share * (g + 1)] = (z @ v[g]).reshape(share, count, -1)
    return out
