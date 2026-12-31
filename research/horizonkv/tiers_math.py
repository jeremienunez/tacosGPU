"""The arithmetic of the KV tiers study that the edge probe does not hold.

Five ways to round the keys and values of one layer, the rule that says which positions a
query reads from the near cache, an attention that reads two caches, and two measures taken
on the reference. The conditions and the run are in tiers.py."""
import functools
import math
import sys
from collections import namedtuple
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "edge"))
from model_probe_math import HEAD, qdq  # noqa: E402

KV_HEADS, SIGN_SEED = 8, 20261231
# kind: "exact" keeps the 32-bit values. "grouped" is the rounding of the edge study, one
# scale per `group` channels of one position. "paged" has one scale per channel and per
# page of `group` positions. "turned" rounds like "grouped" after a rotation. "lloyd" is
# the record of HorizonKV: signs, rotation, one RMS per vector, levels of Lloyd and Max.
# centred: remove the mean of the first positions before rounding, put it back after.
Codec = namedtuple("Codec", "kind bits group centred", defaults=(0, 0, False))


def hadamard(size=HEAD):
    """The orthonormal Walsh-Hadamard matrix: symmetric, and its own inverse."""
    matrix = np.ones((1, 1), dtype='f')
    while len(matrix) < size:
        matrix = np.block([[matrix, matrix], [matrix, -matrix]])
    return matrix / np.float32(math.sqrt(size))


@functools.lru_cache
def lloyd_max(bits, rounds=3000):
    """Levels and thresholds of least squared error for a unit normal value."""
    def density(t):
        return math.exp(-t * t / 2) / math.sqrt(2 * math.pi)

    def below(t):
        return (1 + math.erf(t / math.sqrt(2))) / 2

    levels = np.linspace(-2, 2, 1 << bits)
    for _ in range(rounds):
        edges = [-math.inf, *((levels[:-1] + levels[1:]) / 2), math.inf]
        levels = np.array([(density(a) - density(b)) / (below(b) - below(a))
                           for a, b in zip(edges, edges[1:])])
    return levels.astype('f'), ((levels[:-1] + levels[1:]) / 2).astype('f')


def paged(x, bits, page):
    """Round with one binary16 scale per channel and per page of consecutive positions."""
    *lead, size, width = x.shape
    a = x.reshape(*lead, size // page, page, width)
    limit = (1 << (bits - 1)) - 1
    scale = (np.abs(a).max(-2, keepdims=True) / limit).astype('e').astype('f')
    safe = np.where(scale == 0, 1, scale)
    return (np.clip(np.rint(a / safe), -limit, limit) * scale).reshape(x.shape)


def lloyd(x, bits):
    """Round the turned vector against the normal levels, scaled by its own RMS."""
    levels, edges = lloyd_max(bits)
    signs = np.random.default_rng(SIGN_SEED).choice(np.array([-1, 1], dtype='f'), x.shape[-1])
    turn = hadamard(x.shape[-1])
    y = (x * signs) @ turn
    rms = np.maximum(np.sqrt(np.mean(y * y, -1, keepdims=True)), 1e-7).astype('e').astype('f')
    return ((levels[np.digitize(y / rms, edges)] * rms) @ turn) * signs


def rounded(x, codec, first=0):
    """`x` of shape (..., positions, 128) as a cache built with `codec` gives it back."""
    if codec.kind == "exact":
        return x
    mean = 0
    if codec.centred:
        mean = x[..., :first, :].mean(-2, keepdims=True).astype('e').astype('f')
    rest = x - mean
    if codec.kind == "grouped":
        out = qdq(rest, codec.bits, group=codec.group)
    elif codec.kind == "paged":
        out = paged(rest, codec.bits, codec.group)
    elif codec.kind == "turned":
        turn = hadamard(x.shape[-1])
        out = qdq(rest @ turn, codec.bits, group=codec.group) @ turn
    else:
        out = lloyd(rest, codec.bits)
    return out + mean


def relative_error(reference, candidate):
    """RMS of the difference over RMS of the reference."""
    return float(np.sqrt(np.mean((candidate - reference) ** 2) / np.mean(reference ** 2)))


def reads_near(size, recent=0, first=0, page=0):
    """near[t, j]: the query at position t reads position j from the near cache when j is
    one of the last `recent` positions, one of the `first` of the text, or in the page of
    t, which is not full yet. Every other position is read from the far cache."""
    t, j = np.arange(size)[:, None], np.arange(size)[None, :]
    near = (t - j < recent) | (j < first)
    if page:
        near = near | (t // page == j // page)
    return near & (j <= t)


def bias(x, first):
    """What the keys or the values of one layer of the reference look like, for `x` of
    shape (texts, heads, positions, 128).

    `mean_over_spread`: norm of the mean row over the RMS distance of a row to it.
    `first_to_rest`: cosine of the mean of the first positions and of the mean of the others.
    `shrink`: RMS of the later rows over their RMS once that first mean is removed.
    `channels`: largest RMS of a channel over the median one."""
    mean = x.mean(-2)
    spread = np.sqrt(np.mean(np.sum((x - mean[..., None, :]) ** 2, -1), -1))
    head, rest = x[..., :first, :].mean(-2), x[..., first:, :]
    tail = rest.mean(-2)
    cosine = np.sum(head * tail, -1) / (np.linalg.norm(head, axis=-1) * np.linalg.norm(tail, axis=-1))
    left = rest - head[..., None, :]
    channel = np.sqrt(np.mean(x * x, -2))
    report = dict(mean_over_spread=np.mean(np.linalg.norm(mean, axis=-1) / spread),
                  first_to_rest=np.mean(cosine),
                  shrink=np.sqrt(np.mean(rest ** 2) / np.mean(left ** 2)),
                  channels=np.mean(channel.max(-1) / np.median(channel, -1)))
    return {name: round(float(value), 4) for name, value in report.items()}


def mass(probs, late, windows, first):
    """Share of the weights of the queries from position `late` that falls on the last
    positions of each window, and on the first positions of the text."""
    size = probs.shape[-1]
    age = np.arange(size)[:, None] - np.arange(size)[None, :]
    rows = probs[..., late:, :]
    report = {f"last{w}": (rows * (age < w)[late:]).sum(-1).mean() for w in windows}
    report[f"first{first}"] = rows[..., :first].sum(-1).mean()
    return {name: round(float(value), 4) for name, value in report.items()}


def attention(q, k, v, near, report=None):
    """The attention of the edge probe, with two caches.

    `k` and `v` are pairs (near, far) and `near[m, t, j]` says which one the query at
    position t of condition m reads for position j. Every position is still read: nothing
    is dropped. `report` receives the weights of the first condition, the reference."""
    (k_near, k_far), (v_near, v_far) = k, v
    size = q.shape[-2]
    pair = q.reshape(*q.shape[:2], KV_HEADS, 2 * size, HEAD)
    scale = np.float32(1 / math.sqrt(HEAD))

    def scores(keys):
        return ((pair @ keys.swapaxes(-1, -2)) * scale).reshape(*q.shape[:-1], size)

    near = near[:, None, None]
    logits = np.where(near, scores(k_near), scores(k_far))
    future = np.triu_indices(size, 1)
    logits[..., future[0], future[1]] = -np.inf
    probs = np.exp(logits - logits.max(-1, keepdims=True))
    probs /= probs.sum(-1, keepdims=True)
    if report:
        report(probs[0])
    folded = (*pair.shape[:-1], size)
    y = (probs * near).reshape(folded) @ v_near + (probs * ~near).reshape(folded) @ v_far
    return y.reshape(q.shape).swapaxes(-3, -2).reshape(*q.shape[:2], size, -1)
