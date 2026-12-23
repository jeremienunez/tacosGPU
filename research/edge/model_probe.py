"""Small fixed-weight sensitivity study. For this single SHA only, never a GGUF loader."""
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import sys
import unicodedata

import numpy as np

MODEL_SHA = "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3"
VOCAB, WIDTH, HEAD, GROUP = 151669, 2048, 128, 32
LENGTH = 128
MODES = ("f32", "kv16", "kv8", "kv8_first8", "k8v4", "kv4", "a8")
LONG_MODES = ("f32", "kv16", "kv8", "kv8_first1", "kv8_first8", "k8v4",
              "k8v4_first8", "kv4", "a8", "a8_kv8_first8")
REFINE_MODES = ("f32", "kv16", "kv8", "kv8_g16", "kv8_g8", "kv8_g4", "k16v8", "k8v16")
CORPUS = ("docs/PO.md", "docs/FORMAT.md")
HELD_OUT = ("docs/BDD.md", "crates/tacosgpu-core/src/q1.rs")
# Byte offsets in the pinned GGUF, from the BitGPU manifest at fb2d6c0.
STEP = 7095296
OFF = dict(q=50527424, k=49633984, v=51117760, o=49937600, gate=53182144,
           up=54959808, down=51412672, pre=49929408, post=54951616,
           qnorm=51117248, knorm=49928896)


def probes(header):
    """Fixed test token streams. Longest in-vocabulary prefix, no chat template or BPE."""
    tag = b'tokenizer.ggml.tokens'
    p = header.index(tag) + len(tag)
    kind, element, count = struct.unpack_from('<IIQ', header, p)
    assert (kind, element) == (9, 8) and VOCAB <= count < 200000
    p += 16
    index = {}
    for i in range(VOCAB):
        size = struct.unpack_from('<Q', header, p)[0]
        p += 8
        assert p + size <= len(header)
        index.setdefault(header[p:p+size].decode(), i)
        p += size
    texts = [
        " ".join(f"The train from {a} reaches {b} at gate {3*i+1}. A passenger buys a ticket."
                 for i, (a, b) in enumerate(zip("ABCDEFGHIJKLM", "MNOPQRSTUVWXY"))),
        " ".join(f"Le bateau {n} quitte le port. Le vent souffle vers le nord et le ciel est clair."
                 for n in range(12)),
        " ".join(f"fn step_{i}(x: i32) -> i32 {{ (x * {i+1}) + {i+2} }}" for i in range(12)),
        " ".join(f"{i} + {i+1} = {2*i+1}." for i in range(32)),
    ]
    if LENGTH == 512:
        root = Path(__file__).resolve().parents[2]
        texts = []
        for name in CORPUS:
            raw = (root/name).read_bytes()
            print("CORPUS", name, hashlib.sha256(raw).hexdigest())
            plain = unicodedata.normalize("NFKD", raw.decode()).encode("ascii", "ignore").decode()
            texts.append(" ".join(plain.split()))
    rows = []
    for text in texts:
        ids = []
        for word in re.findall(r" ?[A-Za-z]+| ?[0-9]| ?[^A-Za-z0-9 ]+| +", text):
            word = word.replace(" ", "Ġ")
            while word:
                j = next(j for j in range(len(word), 0, -1) if word[:j] in index)
                ids.append(index[word[:j]])
                word = word[j:]
        assert len(ids) >= LENGTH
        rows.append(ids[:LENGTH])
    return np.array(rows, dtype='<i4')


def expand(data, off, rows, cols, ids=None):
    """Return one matrix for the analysis, never expand the entire checkpoint."""
    raw = np.frombuffer(data, 'u1', count=rows*(cols//128)*18, offset=off)
    blocks = raw.reshape(rows, cols//128, 18)
    if ids is not None:
        blocks = blocks[ids]
    scales = blocks[..., :2].copy().view('<f2').astype('f')
    signs = np.unpackbits(blocks[..., 2:], axis=-1, bitorder='little').astype('f')
    signs *= 2
    signs -= 1
    signs *= scales
    return signs.reshape(*blocks.shape[:-2], cols)


def qdq(x, bits, half=True, group=GROUP):
    """Symmetric groups. Quantize with the rounded stored scale."""
    a = x.reshape(-1, group)
    limit = (1 << (bits-1))-1
    scale = np.max(np.abs(a), axis=-1, keepdims=True) / limit
    if half:
        scale = scale.astype('e').astype('f')
    safe = np.where(scale == 0, 1, scale)
    return (np.clip(np.rint(a / safe), -limit, limit)*scale).reshape(x.shape)


def project(x, weight):
    # All conditions go through one batched matrix multiply with the same weights.
    a = x.copy()
    for m, name in enumerate(MODES):
        if name.startswith('a8'):
            a[m] = qdq(a[m], 8, half=False)
    return (a.reshape(-1, a.shape[-1]) @ weight.T).reshape(*x.shape[:-1], len(weight))


def norm(x, gain):
    return x * (1.0 / np.sqrt(np.mean(x*x, axis=-1, keepdims=True)+1e-6)) * gain


def angles(length):
    # YaRN, baseline 8192, factor 4, beta_fast=32, beta_slow=1, theta=10^6.
    i = np.arange(64)
    def cutoff(beta):
        return 64 * math.log(8192/(2*math.pi*beta), 1e6)
    lo, hi = math.floor(cutoff(32)), math.ceil(cutoff(1))
    mix = np.clip((i-lo)/(hi-lo), 0, 1)
    freq = (1-.75*mix) * 1e6**(-i/64)
    t = np.outer(np.arange(length), freq)
    gain = np.float32(1 + .1*math.log(4))
    return (gain*np.cos(t)).astype('f'), (gain*np.sin(t)).astype('f')


def rotate(x, cs):
    x = x.reshape(*x.shape[:-1], -1, HEAD).swapaxes(-2, -3)
    a, b = np.split(x, 2, axis=-1)
    c, s = cs
    return np.concatenate([a*c-b*s, b*c+a*s], axis=-1)


def cache(x, key):
    # Each row depends only on its own token. Prefix preservation is causal.
    out = x.copy()
    for i, name in enumerate(MODES):
        mode = name.removeprefix('a8_')
        if mode in ('f32', 'a8'):
            continue
        if mode == 'kv16' or (mode == 'k16v8' and key) or (mode == 'k8v16' and not key):
            out[i] = x[i].astype('e')
            continue
        bits = 4 if mode == 'kv4' or (mode.startswith('k8v4') and not key) else 8
        group = int(mode.split('_g')[1]) if '_g' in mode else GROUP
        out[i] = qdq(x[i], bits, group=group)
        if '_first' in mode:
            prefix = int(mode.split('_first')[1])
            out[i, ..., :prefix, :] = x[i, ..., :prefix, :].astype('e')
    return out


def attention(q, k, v):
    # Fold query heads in pairs, keeping the 8 K/V heads shared.
    size = q.shape[-2]
    pair = q.reshape(*q.shape[:2], 8, 2*size, HEAD)
    logits = (pair @ k.swapaxes(-1, -2)) * np.float32(1/math.sqrt(HEAD))
    logits = logits.reshape(*q.shape[:-1], size)
    logits[..., np.triu_indices(size, 1)[0], np.triu_indices(size, 1)[1]] = -np.inf
    probs = np.exp(logits - logits.max(-1, keepdims=True))
    probs /= probs.sum(-1, keepdims=True)
    y = probs.reshape(*pair.shape[:-1], size) @ v
    return y.reshape(q.shape).swapaxes(-3, -2).reshape(*q.shape[:2], size, WIDTH)


def capture(stream, offset, x, y):
    # One teacher-forced position. Export no prompts, only temporary numerical arrays.
    if stream is not None:
        stream.write(struct.pack("<III", offset, len(x), len(y)))
        stream.write(x.astype('<f4').tobytes())
        stream.write(y.astype('<f4').tobytes())


def trunk(data, ids, stream=None):
    emb = expand(data, 5953312, VOCAB, WIDTH, ids)
    h = np.repeat(emb[None], len(MODES), axis=0)
    cs = angles(ids.shape[1])
    for layer in range(28):
        def vec(key, n=WIDTH):
            return np.frombuffer(data, '<f4', n, STEP*layer+OFF[key])

        def linear(key, x, rows):
            offset = STEP*layer + OFF[key]
            y = project(x, expand(data, offset, rows, x.shape[-1]))
            capture(stream, offset, x[0, 0, -1], y[0, 0, -1])
            return y

        x = norm(h, vec('pre'))
        def qk(key, rows):
            z = linear(key, x, rows).reshape(*x.shape[:-1], -1, HEAD)
            return rotate(norm(z, vec(key+'norm', HEAD)).reshape(*x.shape[:-1], rows), cs)
        q = qk("q", WIDTH)
        k = cache(qk("k", 1024), True)
        v = cache(linear('v', x, 1024).reshape(*x.shape[:-1], 8, HEAD).swapaxes(-2, -3), False)
        h += linear('o', attention(q, k, v), WIDTH)
        x = norm(h, vec('post'))
        gate = linear('gate', x, 6144)
        swiglu = gate * linear('up', x, 6144) / (1 + np.exp(-np.clip(gate, -80, 80)))
        h += linear('down', swiglu, WIDTH)
        assert np.isfinite(h).all()
        if layer in (0, 13, 27):
            print("LAYER", layer, "rms", np.sqrt(np.mean(h*h, axis=(1, 2, 3))).tolist(), flush=True)
    return norm(h, np.frombuffer(data, '<f4', WIDTH, 5945120))


def metrics(shards):
    # Online log partition, argmax and E_ref[logit_ref - logit_test] for every position.
    z = best = -np.inf
    moment = 0.
    top = -1
    offset = 0
    for block in shards:
        block = block.astype('d')
        high = block.max(-1)
        top = np.where(high > best, block.argmax(-1)+offset, top)
        best = np.maximum(high, best)
        offset += block.shape[-1]
        lse = high + np.log(np.exp(block-high[..., None]).sum(-1))
        new_z = np.logaddexp(z, lse)
        p = np.exp(block[0]-new_z[0, ..., None])
        moment = moment*np.exp((np.asarray(z)-new_z)[0]) + (p*(block[0]-block)).sum(-1)
        z = new_z
    kl = moment + (z-z[0])
    assert np.isfinite(kl).all() and kl.min() > -1e-10
    return top, kl


def main(path, stream=None):
    if path.stat().st_size != 248302272:
        raise ValueError("Unexpected GGUF size")
    with path.open('rb') as f:
        if hashlib.file_digest(f, 'sha256').hexdigest() != MODEL_SHA:
            raise ValueError("Unexpected GGUF digest")
    data = np.memmap(path, mode='r', dtype='u1')
    ids = probes(data[:5945120].tobytes())
    print("PROBE", MODEL_SHA, hashlib.sha256(ids.tobytes()).hexdigest(), np.__version__, flush=True)
    h = trunk(data, ids, stream)
    last_logits = []

    def shards():
        for i in range(0, VOCAB, 2048):
            w = expand(data, 5953312+288*i, min(2048, VOCAB-i), WIDTH)
            block = project(h, w)
            last_logits.append(block[0, 0, -1].copy())
            yield block

    top, kl = metrics(shards())
    capture(stream, 5953312, h[0, 0, -1], np.concatenate(last_logits))
    print("TOP_REFERENCE", top[0, :, -1].tolist())
    for i, mode in enumerate(MODES):
        row = dict(mode=mode, matches=(top[i] == top[0]).sum(-1).tolist(),
                   mean_kl=kl[i].mean(-1).tolist(), p95_kl=float(np.quantile(kl[i], .95)),
                   max_kl=float(kl[i].max()))
        print("QUALITY", json.dumps(row), flush=True)


if __name__ == '__main__':
    if '--long' in sys.argv:
        LENGTH = 512
        MODES = LONG_MODES
    if '--refine' in sys.argv or '--holdout' in sys.argv:
        LENGTH = 512
        MODES = REFINE_MODES
        if '--holdout' in sys.argv:
            CORPUS = HELD_OUT
    if '--capture' in sys.argv:
        with Path(sys.argv[sys.argv.index('--capture')+1]).open('wb') as stream:
            main(Path(sys.argv[1]), stream)
    else:
        main(Path(sys.argv[1]))
