"""The interval of a mean taken on a few texts, each one cut into blocks of positions.

Positions that follow each other are not independent, and a text is not like another. So
a draw takes texts at random, with repeats, then blocks at random inside each of them.
"""
import numpy as np

DRAWS, SEED = 4000, 20270101
# One draw in a hundred falls beyond a bound. Ten texts are few: a bound is then on the wrong
# side of the truth about once in twenty, and once in ten when a few texts lose far more than
# the others. tests/test_study.py measures it on texts drawn from known laws.
SIDE = 1


def weights(texts, seed=SEED, draws=DRAWS):
    """How many times each draw takes each block. `texts` gives the text of each block."""
    texts = np.asarray(texts)
    names = sorted(set(texts.tolist()))
    places = [np.flatnonzero(texts == name) for name in names]
    draw = np.random.default_rng(seed)
    out = np.zeros((draws, len(texts)), "i4")
    for line in out:
        for name in draw.integers(len(names), size=len(names)):
            found = places[name]
            np.add.at(line, found[draw.integers(len(found), size=len(found))], 1)
    return out


def bounds(drawn, sums, counts):
    """The mean per position, then its lower and its upper bound."""
    sums, counts = np.asarray(sums, "d"), np.asarray(counts, "d")
    means = drawn @ sums / (drawn @ counts)
    return sums.sum() / counts.sum(), *np.percentile(means, (SIDE, 100 - SIDE))
