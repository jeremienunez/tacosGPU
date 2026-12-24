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
# Accepted difference on a logit between two processors or two builds of the
# reference runtime. The runtime rounds its intermediate values to 8 bits
# before each product with the 1-bit weights, so a last-digit difference
# between two processors can grow: 0.15 was measured between x86-64 and ARM64
# (docs/REFERENCE.md). The tolerance leaves a factor of three.
TOLERANCE = 0.5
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


def distance(recorded, row):
    """Largest gap between the recorded logits and the same tokens of a fresh row."""
    return max(abs(row[token] - value) for token, value in
               recorded_pairs(recorded[0]) + recorded_pairs(recorded[1]) if token < len(row))


def differences(recorded, row, tolerance=TOLERANCE):
    """Why a freshly computed row is not the recorded one; empty when it is."""
    tops = recorded_pairs(recorded[0])
    found = []
    for token, value in tops + recorded_pairs(recorded[1]):
        if token >= len(row):
            found.append(f"token {token} is outside a vocabulary of {len(row)}")
        elif not abs(row[token] - value) <= tolerance:
            found.append(f"token {token}: {number(row[token])} instead of {number(value)}")
    if found:
        return found
    mean, deviation = mean_and_deviation(row)
    for name, value, expected in [("mean", mean, float(recorded[2])),
                                  ("deviation", deviation, float(recorded[3]))]:
        if not abs(value - expected) <= tolerance:
            found.append(f"{name}: {number(value)} instead of {number(expected)}")
    first = highest(row, 1)[0]
    if first != tops[0][0] and lead(recorded) > 2 * tolerance:
        found.append(f"highest logit on token {first} instead of {tops[0][0]}")
    return found
