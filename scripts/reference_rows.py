"""Summary of one row of logits, and its comparison with a recorded summary.

A row holds one 32-bit float per token of the vocabulary: what the model
gives, after one token, for every possible next token. A full row is 600 kB,
so the repository keeps a summary: the highest values with their token ids, a
regular sample, and the mean and deviation of the whole row. That is enough to
tell another computation of the same row from a wrong one.
Used by reference_outputs.py; needs Python 3.9 and nothing else.
"""
import heapq
import math

TOP = 8                # highest logits kept, each with its token id
SAMPLE_EVERY = 10_000  # and the logit of every 10,000th token id
# The tolerances below serve one comparison only: the reference runtime with
# itself, between two processor architectures. They are not thresholds for
# the engine, which TG-006 defines against an independent scalar F32 oracle.
#
# Accepted difference on a logit between two processors. The reference
# runtime rounds its intermediate values to 8 bits before each product with
# the 1-bit weights, and its x86 and ARM code do not round alike: 0.15 was
# measured between x86-64 and ARM64 (docs/REFERENCE.md). About three times that.
TOLERANCE = 0.5
# Accepted difference on the mean and on the deviation of a whole row, which
# move less than single logits: 0.02 was measured. About three times that.
ROW_TOLERANCE = 0.06
# Lead that a greedy choice needs over the runner-up to be recorded. With
# twice the tolerance, any computation within the tolerance chooses the same.
MARGIN = 2 * TOLERANCE


def number(value):
    """Nine significant digits give back the same 32-bit float."""
    return f"{value:.9g}"


def highest(row, count=TOP):
    """Token ids by falling logit; the lowest id first among equals."""
    return heapq.nlargest(count, range(len(row)), key=lambda token: (row[token], -token))


def mean_and_deviation(row):
    mean = math.fsum(row) / len(row)
    return mean, math.sqrt(math.fsum((value - mean) ** 2 for value in row) / len(row))


def pairs(row, tokens):
    return " ".join(f"{token}:{number(row[token])}" for token in tokens)


def summary(row):
    """The four recorded fields of a row."""
    mean, deviation = mean_and_deviation(row)
    return [pairs(row, highest(row)), pairs(row, range(0, len(row), SAMPLE_EVERY)),
            number(mean), number(deviation)]


def recorded_pairs(text):
    return [(int(token), float(value)) for token, value in
            (pair.split(":") for pair in text.split())]


def lead(recorded):
    """How far the first token is ahead of the second in a recorded summary."""
    tops = recorded_pairs(recorded[0])
    return tops[0][1] - tops[1][1]


def gaps(recorded, row, fresh):
    """Largest gap on a recorded logit, then on the mean or the deviation.

    fresh is the summary of row, recorded the summary it is compared with."""
    logit = max((abs(float(number(row[token])) - value) for token, value in
                 recorded_pairs(recorded[0]) + recorded_pairs(recorded[1]) if token < len(row)),
                default=0.0)
    return logit, max(abs(float(fresh[field]) - float(recorded[field])) for field in (2, 3))


def differences(recorded, row, fresh):
    """Why a freshly computed row is not the recorded one; empty when it is."""
    tops = recorded_pairs(recorded[0])
    found = []
    for token, value in tops + recorded_pairs(recorded[1]):
        if token >= len(row):
            found.append(f"token {token} is outside a vocabulary of {len(row)}")
        elif not abs(row[token] - value) <= TOLERANCE:
            found.append(f"token {token}: {number(row[token])} instead of {number(value)}")
    for name, field in (("mean", 2), ("deviation", 3)):
        if not abs(float(fresh[field]) - float(recorded[field])) <= ROW_TOLERANCE:
            found.append(f"{name}: {fresh[field]} instead of {recorded[field]}")
    first = highest(row, 1)[0]
    if not found and first != tops[0][0] and lead(recorded) > MARGIN:
        found.append(f"highest logit on token {first} instead of {tops[0][0]}")
    return found
