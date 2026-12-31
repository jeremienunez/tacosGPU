"""KV cache by age, by page, by centring and by rotation, on the real weights.

HorizonKV keeps the recent positions at full precision and stores the older ones in blocks
of 16, on 8 bits or on 2 to 4 bits after it has removed a mean vector and turned what is
left (SOURCES.md). This probe asks what each idea gives on our pinned model at 512
positions, with every position still read and none dropped. It runs the edge probe
unchanged: same weights, same texts, same reference, same two criteria.

    python3 research/horizonkv/tiers.py MODEL.gguf            # PO.md and FORMAT.md
    python3 research/horizonkv/tiers.py MODEL.gguf --holdout  # BDD.md and q1.rs

Lines of the output: `QUALITY`, one per condition, as in the edge probe; `PLACES`, the
same losses by quarter of the text; `BIAS`, what the keys and the values of each layer of
the reference look like; `MASS`, where the weights of the attention of the reference fall.
"""
import json
import sys
from collections import namedtuple
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "edge"))
import model_probe as probe  # noqa: E402
from tiers_math import Codec, attention, bias, mass, reads_near, rounded  # noqa: E402

LENGTH = 512
EVERY = 1 << 30
# The first positions of a centred cache give its mean vector and stay in the near cache:
# no position is rounded with a mean that holds a later token.
FIRST = 64
# The first positions of a text often take a large share of the weights whatever their age.
SINKS = 4
MASS_FROM, MASS_WINDOWS = 128, (64, 128)
QUARTERS = 4

EXACT = Codec("exact")
Q8 = Codec("grouped", 8, 16)  # the cache the edge study nominated
HKV4 = Codec("lloyd", 4, 128, centred=True)
# A query reads a position from `near` when it is one of the last `recent`, one of the
# `first` of the text, or in its own page of `page` positions; from `far` otherwise.
Mode = namedtuple("Mode", "near far recent first page", defaults=(0, 0, 0))
MODES = {
    "f32": None,
    "kv8_g16": Mode(Q8, Q8, recent=EVERY),
    "kv8_g128": Mode(Q8, Codec("grouped", 8, 128)),  # the 8-bit record of HorizonKV
    "kv4": Mode(Q8, Codec("grouped", 4, 32)),
    "kv6": Mode(Q8, Codec("grouped", 6, 32)),
    "kv8_t16": Mode(EXACT, Codec("paged", 8, 16), page=16),
    "kv8_t64": Mode(EXACT, Codec("paged", 8, 64), page=64),
    "kv6_t16": Mode(EXACT, Codec("paged", 6, 16), page=16),
    "rot4": Mode(Q8, Codec("turned", 4, 32)),
    "c4": Mode(Q8, Codec("grouped", 4, 32, centred=True), first=FIRST),
    "hkv4": Mode(Q8, HKV4, first=FIRST),
    "hkv3": Mode(Q8, Codec("lloyd", 3, 128, centred=True), first=FIRST),
    "near64_kv4": Mode(Q8, Codec("grouped", 4, 32), recent=64, first=SINKS),
    "near64_kv6": Mode(Q8, Codec("grouped", 6, 32), recent=64, first=SINKS),
    "near64_hkv4": Mode(Q8, HKV4, recent=64, first=FIRST),
}
calls = {"cache": 0, "attention": 0}
edge_metrics = probe.metrics


def near_rule(size):
    """near[m, t, j] for every condition. The reference reads one cache, left untouched."""
    return np.stack([reads_near(size, recent=EVERY) if mode is None else
                     reads_near(size, mode.recent, mode.first, mode.page)
                     for mode in MODES.values()])


def cache(x, key):
    """The two caches of every condition, from the keys or the values of one layer."""
    layer, calls["cache"] = calls["cache"] // 2, calls["cache"] + 1
    print("BIAS", json.dumps(dict(layer=layer, side="key" if key else "value",
                                  **bias(x[0], FIRST))), flush=True)
    near, far = x.copy(), x.copy()
    for i, mode in enumerate(MODES.values()):
        if mode is not None:
            near[i] = rounded(x[i], mode.near)
            far[i] = near[i] if mode.far == mode.near else rounded(x[i], mode.far, FIRST)
    return near, far


def tiered(q, k, v):
    layer, calls["attention"] = calls["attention"], calls["attention"] + 1

    def report(probs):
        print("MASS", json.dumps(dict(layer=layer, **mass(
            probs, MASS_FROM, MASS_WINDOWS, SINKS))), flush=True)

    return attention(q, k, v, near_rule(q.shape[-2]), report)


def placed(shards):
    """The measure of the edge probe, and in which quarter of the text each condition
    loses: a far cache holds more of the text as the position grows."""
    top, kl = edge_metrics(shards)
    for i, name in enumerate(MODES):
        misses = (top[i] != top[0]).reshape(len(top[i]), QUARTERS, -1).sum((0, 2))
        loss = kl[i].reshape(len(kl[i]), QUARTERS, -1).mean((0, 2))
        print("PLACES", json.dumps(dict(mode=name, misses=misses.tolist(),
                                        mean_kl=[round(float(x), 6) for x in loss])), flush=True)
    return top, kl


if __name__ == '__main__':
    probe.LENGTH = LENGTH
    probe.MODES = tuple(MODES)
    if '--holdout' in sys.argv:
        probe.CORPUS = probe.HELD_OUT
    probe.cache = cache
    probe.attention = tiered
    probe.metrics = placed
    probe.main(Path(sys.argv[1]))
