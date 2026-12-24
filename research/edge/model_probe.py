"""Small fixed-weight sensitivity study. For this single SHA only, never a GGUF loader."""
import hashlib
import json
from pathlib import Path
import re
import struct
import sys
import unicodedata

import numpy as np

from model_probe_math import (GROUP, HEAD, VOCAB, WIDTH, angles, attention, expand,
                              metrics, norm, qdq, rotate)

MODEL_SHA = "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3"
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


def project(x, weight):
    # All conditions go through one batched matrix multiply with the same weights.
    a = x.copy()
    for m, name in enumerate(MODES):
        if name.startswith('a8'):
            a[m] = qdq(a[m], 8, half=False)
    return (a.reshape(-1, a.shape[-1]) @ weight.T).reshape(*x.shape[:-1], len(weight))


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
