"""The formats of a KV cache: what the attention reads once a key or a value is rounded.

An array holds (..., positions, channels), the channels of one head. Each function works
with numpy and with cupy, and gives back 32-bit values.
"""
from collections import namedtuple

import numpy as np

try:
    import cupy
except ImportError:  # the checks without a graphics card
    cupy = None

# bits: 32 keeps the value, 16 is binary16, fewer are whole steps with one binary16 scale.
# group: channels that share a scale, in one position.
# page: positions in a row that share a scale, for one channel.
Format = namedtuple("Format", "bits group page", defaults=(0, 0))
EXACT, HALF = Format(32), Format(16)
# A binary16 under the smallest normal value may be read as zero by a graphics card, and a
# larger one than the largest has no value: both are settled here, as the engine will do.
SMALLEST, LARGEST = 2.0 ** -14, 65504.0


def library(x):
    return cupy.get_array_module(x) if cupy else np


def halves(x):
    xp = library(x)
    out = xp.clip(x, -LARGEST, LARGEST).astype("e").astype("f")
    return xp.where(xp.abs(out) < SMALLEST, 0, out).astype("f")


def steps(x, bits, axis):
    """Whole steps of a scale shared along `axis`: the largest magnitude over the last step."""
    xp, limit = library(x), (1 << bits - 1) - 1
    scale = (xp.abs(x).max(axis, keepdims=True) / limit).astype("e").astype("f")
    return xp.clip(xp.rint(x / xp.where(scale == 0, 1, scale)), -limit, limit) * scale


def rounded(x, form):
    if form.bits == 32:
        return x
    if form.bits == 16:
        return halves(x)
    *lead, size, width = x.shape
    if form.page:
        # A page that is not full is not rounded: the attention reads it from the exact cache.
        full = size // form.page * form.page
        pages = x[..., :full, :].reshape(*lead, full // form.page, form.page, width)
        out = x.copy()
        out[..., :full, :] = steps(pages, form.bits, -2).reshape(*lead, full, width)
        return out
    return steps(x.reshape(-1, form.group), form.bits, -1).reshape(x.shape)


def bits_for_each_value(form, channels):
    """What one value costs in the cache, its share of the scale included."""
    if form.bits >= 16:
        return form.bits
    return form.bits + 16 / (form.page or min(form.group, channels))
