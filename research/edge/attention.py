"""Reproducible, one-step grouped attention stress test. Python 3.11+, NumPy."""
import csv
from pathlib import Path
import numpy as np

from model_probe import qdq

PROFILES = ('normal', 'persistent_keys', 'bursty_values')
LENGTHS = (128, 513, 2048, 4097)
MODES = ('fp16', 'kv8', 'k8v4', 'kv4', 'token8', 'channel8', 'token4', 'channel4', 'token2', 'channel2')
SEEDS = 24


def samples(profile, length, seed):
    # One KV head, two query heads, one query position. Same data for all policies.
    rng = np.random.default_rng([419, length, seed])
    q = rng.standard_normal((2, 128), dtype=np.float32)
    k, v = rng.standard_normal((2, length, 128), dtype=np.float32)
    if profile == "persistent_keys":
        k[:, ::32] *= 16.
        # Hold average RMS fixed. Do not give the score scale a 3x advantage.
        k /= np.sqrt(np.mean(k*k))
    if profile == "bursty_values":
        v[::41] *= 16.
        v /= np.sqrt(np.mean(v*v))
    return q, k, v


def dense(q, k, v):
    scores = (q.astype('d') @ k.astype('d').T) / np.sqrt(128.)
    scores -= scores.max(axis=1, keepdims=True)
    logp = scores - np.log(np.exp(scores).sum(1, keepdims=True))
    return np.exp(logp) @ v.astype('d'), logp


def online(q, k, v, tile):
    # Shared K/V tile and separate running maximum, denominator and vector per Q.
    m = np.full((len(q), 1), -np.inf, dtype='f')
    z = np.zeros_like(m)
    y = np.zeros_like(q)
    for start in range(0, len(k), tile):
        b = slice(start, start+tile)
        s = (q @ k[b].T) * np.float32(128.**-.5)
        new = np.maximum(m, s.max(1, keepdims=True))
        adjust = np.exp(m-new)
        p = np.exp(s-new)
        y = y*adjust + p @ v[b]
        z = z*adjust + p.sum(1, keepdims=True)
        m = new
    return y/z


def asymmetric(a, bits):
    # 32 entries with a half-precision offset and a half-precision step.
    groups = a.reshape(-1, 32)
    lo = groups.min(1, keepdims=True).astype('e').astype('f')
    step = ((groups.max(1, keepdims=True)-lo)/(2**bits-1)).astype('e').astype('f')
    step = np.maximum(step, np.float32(0))
    code = np.clip(np.rint((groups-lo)/np.where(step > 0, step, 1)), 0, 2**bits-1)
    return (lo+step*code).reshape(a.shape)


def policy(k, v, mode):
    if mode == 'fp16':
        return k.astype('e').astype('f'), v.astype('e').astype('f')
    if mode.startswith(('channel', 'token')):
        # K groups across completed runs of 32 past tokens, V within each token.
        # The incomplete suffix remains FP16. This variant only simulates the final query.
        bits = int(mode[-1])
        n = len(k)//32*32
        a, b = k.astype('e').astype('f'), v.astype('e').astype('f')
        if mode.startswith('channel'):
            a[:n] = asymmetric(k[:n].T, bits).T
        else:
            a[:n] = asymmetric(k[:n], bits)
        b[:n] = asymmetric(v[:n], bits)
        return a, b
    return qdq(k, 4 if mode == 'kv4' else 8), qdq(v, 8 if mode == 'kv8' else 4)


def compare(profile, length):
    metrics = {m: [] for m in MODES}
    worst = 0.
    for seed in range(SEEDS):
        q, k, v = samples(profile, length, seed)
        ref, logp = dense(q, k, v)
        norm = np.linalg.norm(ref, axis=-1)
        for tile in (32, 128):
            delta = np.linalg.norm(online(q, k, v, tile)-ref, axis=-1)
            worst = max(worst, float(np.max(delta/norm)))
        for mode in MODES:
            a, b = policy(k, v, mode)
            out, other = dense(q, a, b)
            d = np.linalg.norm(out-ref, axis=-1) / norm
            kl = np.sum(np.exp(logp)*(logp-other), axis=-1)
            assert np.isfinite(d).all() and kl.min() > -1e-10
            metrics[mode].extend(zip(d, kl))
    assert worst < 2e-5
    for mode, obs in metrics.items():
        d, kl = np.array(obs).T
        yield [profile, length, mode, d.size, np.median(d), np.quantile(d, .95),
               np.mean(kl), np.max(kl), worst]


if __name__ == '__main__':
    target = Path(__file__).parent / 'data' / 'attention.csv'
    with target.open('w') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(['profile', 'context', 'layout', 'heads', 'rel_l2_median',
                         'rel_l2_p95', 'attention_kl_mean', 'attention_kl_max',
                         'online_max_rel_l2_across_tiles'])
        for profile in PROFILES:
            for length in LENGTHS:
                for row in compare(profile, length):
                    writer.writerow(row[:4]+[f'{v:.8g}' for v in row[4:]])
                    if length == 2048:
                        print(profile, row[2], 'median, p95 (%)', np.round(100*np.array(row[4:6]), 3))
    print(target)
