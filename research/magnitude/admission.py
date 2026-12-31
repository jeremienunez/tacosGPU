#!/usr/bin/env python3
"""What Magnitude's admission rule allows on one-bit and ternary weights.

Magnitude admits a faster kernel when its relative RMS error from the default
kernel stays under `2^-1.85 * sqrt(b)`, where `b` is the relative rounding noise
of the stored weights (SOURCES.md, "Admission"). The first table computes `b` and
the allowance for four code sets, from the formula read in their source. The
second table measures, on a synthetic one-bit projection, the error of changes we
could make: fewer bits for the activations, or weights read with wrong signs.

Standard library only, fixed seed: the same lines at every run.
"""
import math
import random

MARGIN_BITS = 1.85
BF16_FLOOR = 1.660e-3
COLUMNS, ROWS, GROUP = 2048, 512, 32


def weight_noise(codes, group):
    """Relative RMS rounding noise of a sorted code set under a Gaussian weight."""
    count = len(codes)
    if count <= 3:
        scale = 1 / math.sqrt(sum(c * c for c in codes) / count)
    else:
        scale = math.sqrt(2 * math.log(group * 0.55 + 1)) / max(abs(c) for c in codes)
    noise = power = 0.0
    for i, code in enumerate(codes):
        if i == 0:
            width = codes[1] - codes[0]
        elif i == count - 1:
            width = codes[-1] - codes[-2]
        else:
            width = (codes[i + 1] - codes[i - 1]) / 2
        x, cell = code * scale, (width * scale) ** 2 / 12
        weight = math.exp(-x * x / 2) * width * scale
        noise += weight * cell
        power += weight * (x * x + cell)
    return math.sqrt(noise / power)


def allowance(noise):
    return 2 ** -MARGIN_BITS * math.sqrt(max(noise, BF16_FLOOR))


def relative_error(reference, candidate):
    error = sum((c - r) ** 2 for r, c in zip(reference, candidate))
    return math.sqrt(error / sum(r * r for r in reference))


def quantized(values, bits):
    """Symmetric rounding with one scale per group of 32, as our INT8 lab does."""
    top, out = 2 ** (bits - 1) - 1, []
    for start in range(0, len(values), GROUP):
        group = values[start:start + GROUP]
        step = max(abs(v) for v in group) / top
        out += [max(-top, min(top, round(v / step))) * step for v in group]
    return out


def main():
    print("table,case,weight_noise,allowance")
    codebooks = {
        "one bit (Q1_0)": ([-1, 1], 128),
        "ternary (TQ2_0)": ([-1, 0, 1], 256),
        "sixteen codes (Q4_0)": (list(range(-8, 8)), 32),
        "256 codes (Q8_0)": (list(range(-128, 128)), 32),
    }
    limits = {}
    for name, (codes, group) in codebooks.items():
        noise = weight_noise(codes, group)
        limits[name] = allowance(noise)
        print(f"allowance,{name},{noise:.4f},{limits[name]:.4f}")
    assert abs(weight_noise([-1, 1], 128) - 0.5) < 1e-12, "one bit: noise is one half"
    limit = limits["one bit (Q1_0)"]

    rng = random.Random(20261231)
    x = [rng.gauss(0, 1) for _ in range(COLUMNS)]
    signs = [[rng.choice((-1, 1)) for _ in range(COLUMNS)] for _ in range(ROWS)]
    project = lambda rows, values: [sum(s * v for s, v in zip(row, values)) for row in rows]
    reference = project(signs, x)
    print("table,case,relative_rms_error,share_of_the_one_bit_allowance")
    for bits in (8, 6, 4, 3):
        error = relative_error(reference, project(signs, quantized(x, bits)))
        print(f"measured,activations on {bits} bits,{error:.4f},{error / limit:.3f}")
    for wrong in (0.001, 0.005, 0.01, 0.02):
        flipped = [[-s if rng.random() < wrong else s for s in row] for row in signs]
        error = relative_error(reference, project(flipped, x))
        print(f"measured,{wrong:.1%} of the signs wrong,{error:.4f},{error / limit:.3f}")


if __name__ == "__main__":
    main()
