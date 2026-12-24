"""The values that the oracle of the row operators works on.

Single values for the two elementary functions, sweeps over the 32-bit words, and rows
for the four operators. A row is a list of values or a `Drawn` row: a count of values
drawn in a range by the generator of operator_float32.py, which the Rust tests repeat.
The widths 128, 2048 and 6144 are those of the pinned model; 512 and 4096 are contexts.
"""
import math
from collections import namedtuple

from operator_float32 import bits, from_bits, to_f32

Drawn = namedtuple("Drawn", "count seed low high")
Sweep = namedtuple("Sweep", "first last step")


def row(*values):
    return [to_f32(value) for value in values]


def around(value):
    """A value and its two neighbours among the 32-bit floats."""
    word = bits(to_f32(value))
    return [from_bits(word - 1), from_bits(word), from_bits(word + 1)]


SMALLEST, LARGEST = from_bits(0x00000001), from_bits(0x7F7FFFFF)
SMALLEST_NORMAL, LARGEST_SUBNORMAL = from_bits(0x00800000), from_bits(0x007FFFFF)
EPSILON = to_f32(1e-6)  # qwen3.attention.layer_norm_rms_epsilon of the pinned model

SQRT_VALUES = (
    [0.0, -0.0, SMALLEST, from_bits(2), from_bits(3), LARGEST_SUBNORMAL, SMALLEST_NORMAL]
    + around(0.25) + around(1.0) + around(2.0) + around(4.0) + around(4095.0 * 4095.0)
    + row(0.5, 3.0, 9.0, 25.0, 1e6, 16777216.0, 1e-10, 1e10, 1e-38, 1e38)
    + [LARGEST, math.inf, math.nan, -1.0, -SMALLEST, -math.inf]
)
# Every 8191st word from the smallest positive float to the largest.
SQRT_SWEEP = Sweep(0x00000001, 0x7F7FFFFF, 8191)

# One pass over the 2,240,020,482 floats from -104.5 to 89.5 found the only values whose
# result changes when k is cut instead of rounded (7), or when the sum stops one term
# before r^12 / 12! (2). They are here so that neither choice can change unseen.
EXP_ROUNDING_OF_K = [0x40315B33, 0x41902323, 0xBF157C82, 0xBFAB7CE4, 0xC00498A0, 0xC0B06073,
                     0xC2ABB454]
EXP_TWELFTH_TERM = [0x4283070F, 0xBF81EADF]
EXP_VALUES = (
    [0.0, -0.0, SMALLEST, -SMALLEST, math.inf, -math.inf, math.nan]
    + row(1.0, -1.0, 0.5, -0.5, 1e-10, -1e-10, 10.0, -10.0, 50.0, -50.0, 88.0, -87.0)
    + around(math.log(2.0)) + around(math.log(2.0) / 2) + around(-math.log(2.0) / 2)
    # Where the result leaves the range: ln of the largest float, of 2^-126, 2^-149, 2^-150.
    + around(88.72283905206835) + around(-87.33654475055310)
    + around(-103.27892990343184) + around(-103.97207708399179)
    + around(89.0) + around(-104.0) + row(100.0, 1e30, -1000.0, -1e30)
    + [from_bits(word) for word in EXP_ROUNDING_OF_K + EXP_TWELFTH_TERM]
)
# Every 8209th word from 0 to 89.5 and from -0 to -104.5: past both ends of the range
# where the result is neither infinite nor zero.
EXP_SWEEPS = (
    Sweep(0x00000000, bits(to_f32(89.5)), 8209),
    Sweep(0x80000000, bits(to_f32(-104.5)), 8209),
)

RMS_NORM = (
    # name, epsilon, gain, values
    ("three_four", 0.0, row(1.0, 1.0), row(3.0, 4.0)),
    ("model_epsilon", EPSILON, row(1.0, 0.5, -2.0, 1.5, 0.25, 3.0, 1.0, 0.125),
     row(0.1, -0.2, 0.3, -0.4, 0.5, -0.6, 0.7, -0.8)),
    ("single_value", EPSILON, row(0.5), row(-2.5)),
    ("zero_row", EPSILON, row(1.0, -1.0, 2.0), [0.0, -0.0, 0.0]),
    ("two_rows", EPSILON, row(1.0, 2.0, 3.0, 4.0), row(1.0, 1.0, 1.0, 1.0, 100.0, -200.0, 300.0, -400.0)),
    ("small_values", EPSILON, row(1.0, 1.0, 1.0), row(1e-30, -2e-30, 3e-30)),
    ("small_values_no_epsilon", 0.0, row(1.0, 1.0, 1.0), row(1e-15, -2e-15, 3e-15)),
    ("large_values", EPSILON, row(1.0, 1.0, 1.0), row(1e18, -2e18, 3e18)),
    ("subnormal_values", EPSILON, row(1.0, 1.0), [SMALLEST, -LARGEST_SUBNORMAL]),
    ("width_2048", EPSILON, Drawn(2048, 0x9E3779B9, 0.5, 1.5), Drawn(2048, 0x85EBCA6B, -4.0, 4.0)),
    ("heads_16_of_128", EPSILON, Drawn(128, 0xC2B2AE35, 0.5, 1.5), Drawn(2048, 0x27D4EB2F, -4.0, 4.0)),
    # Two cases where a square kept in 64 bits would give other words: the squares are
    # rounded to 32 bits before they are added, as the reference runtime does.
    ("squares_in_32_bits", EPSILON, row(1.0, 1.0), row(0.1, 0.4)),
    ("squares_in_32_bits_width_2048", EPSILON, Drawn(2048, 0x9E3779B9, 0.5, 1.5),
     Drawn(2048, 0xDAA66D13, -4.0, 4.0)),
    # And one where adding epsilon to a mean still in 64 bits would: the mean is rounded
    # to 32 bits first.
    ("mean_rounded_before_epsilon", EPSILON, row(1.0, 1.0), row(0.6, 0.7)),
    # Two rows of one value. Each value times the scale, 0.5, falls under the smallest
    # normal float and is rounded there, before the gain brings it back up.
    ("product_under_the_smallest_normal", 4.0, [LARGEST], [SMALLEST, from_bits(3)]),
)

SWIGLU = (
    # name, gate, up
    ("around_zero", [0.0, -0.0] + row(1e-20, -1e-20, 1.0, -1.0, 0.5, -0.5),
     row(1.0, 1.0, 1.0, 1.0, 2.0, 2.0, -3.0, -3.0)),
    ("large_gates", row(20.0, -20.0, 88.0, -88.0, 100.0, -100.0, 1e30, -1e30),
     row(1.0, 1.0, 0.5, 0.5, -2.0, -2.0, 1e-30, 1e30)),
    ("where_the_exponential_overflows", around(-88.72283905206835) + row(-88.73, -89.0),
     row(1.0, 1.0, 1.0, -1.0, 1e30)),
    ("zero_up", row(3.0, -3.0), [0.0, -0.0]),
    ("width_6144", Drawn(6144, 0x165667B1, -8.0, 8.0), Drawn(6144, 0xD3A2646C, -4.0, 4.0)),
    # The same loss in the quotient gate / (1 + e^-gate), before the product.
    ("quotient_under_the_smallest_normal", [SMALLEST, from_bits(3)], [LARGEST, LARGEST]),
)

SOFTMAX = (
    # name, scores
    ("single_score", row(3.5)),
    ("equal_scores", row(1.0, 1.0, 1.0, 1.0)),
    ("one_and_two_thirds", row(0.0, math.log(2.0))),
    ("signed_zeros", [-0.0, 0.0, -0.0]),
    ("far_apart", row(-1000.0, 0.0, 1000.0)),
    ("largest_floats", [LARGEST, -LARGEST, 0.0]),
    ("ramp", row(-5.0, -4.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0)),
    ("near_the_bottom", row(0.0, -86.0, -87.0, -87.5, -100.0, -103.5, -104.5)),
    ("context_512", Drawn(512, 0xFD7046C5, -12.0, 12.0)),
    ("context_4096", Drawn(4096, 0xB55A4F09, -30.0, 30.0)),
)

ADD = (
    # name, state, update
    ("plain", row(1.0, -2.5, 0.1, 1e10), row(2.0, 2.5, 0.2, 1.0)),
    ("ties_to_even", [1.0, 1.0, from_bits(0x3F800001), 16777216.0],
     [from_bits(0x33800000), from_bits(0x33800001), from_bits(0x33800000), 1.0]),
    ("signed_zeros", [0.0, -0.0, -0.0, 1.5], [-0.0, -0.0, 0.0, -1.5]),
    ("subnormal_sums", [SMALLEST, LARGEST_SUBNORMAL, SMALLEST_NORMAL],
     [SMALLEST, SMALLEST, -SMALLEST]),
    ("largest_floats", [LARGEST, -LARGEST], [-LARGEST, from_bits(0x73000000)]),
    ("width_2048", Drawn(2048, 0x1B873593, -4.0, 4.0), Drawn(2048, 0xCC9E2D51, -0.5, 0.5)),
)
