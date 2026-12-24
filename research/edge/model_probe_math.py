"""The arithmetic of the sensitivity study that does not depend on the tested conditions.

Dimensions of the pinned model, one packed matrix read from the file, rounding to a few
bits, the operators of the attention and the comparison of rows of logits. The conditions
and the run are in model_probe.py."""
import math

import numpy as np

VOCAB, WIDTH, HEAD, GROUP = 151669, 2048, 128, 32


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
