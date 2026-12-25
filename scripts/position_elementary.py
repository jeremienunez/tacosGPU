"""The logarithm, the sine and the cosine of the rotary positions, written a second time.

Each function follows docs/POSITIONS.md operation for operation, in Python: 64-bit
floats, whole numbers, one rounding to 32 bits at the end. It shares no code with the
Rust crate. Fed with the same word it must give the same word on every machine.
"""
import math
from functools import lru_cache

from operator_float32 import bits, from_bits, to_f32
from operator_mirror import LN2_HIGH, LN2_LOW

ROOT_TWO = 1.4142135623730951
HALF_PI = 1.5707963267948966
assert ROOT_TWO.hex() == "0x1.6a09e667f3bcdp+0"
assert HALF_PI.hex() == "0x1.921fb54442d18p+0"
# The first 256 binary digits of 2 / pi after the point, most significant word first.
TWO_OVER_PI = (0xA2F9836E4E441529, 0xFC2757D1F534DDC0, 0xDB6295993C439041, 0xFE5163ABDEBBC561)
# How many terms each sum has after its first.
LN_TERMS, SINE_TERMS, COSINE_TERMS = 12, 9, 10
MASK128 = (1 << 128) - 1


def ln_wide(x):
    """ln x in 64 bits, for a positive finite x: x = 2^e m with m between root 1/2 and
    root 2, s = (m - 1) / (m + 1), ln m = 2 (s + s^3 / 3 + ... + s^25 / 25)."""
    m, e = math.frexp(x)
    m, e = m * 2.0, e - 1
    if m > ROOT_TWO:
        m, e = m * 0.5, e + 1
    s = (m - 1.0) / (m + 1.0)
    z = s * s
    total = 0.0
    for n in range(LN_TERMS, -1, -1):
        total = 1.0 / (2 * n + 1) + z * total
    return e * LN2_HIGH + (2.0 * s * total + e * LN2_LOW)


def ln_f32(x):
    """One of the two 32-bit floats around ln x. Zero gives minus infinity, a negative
    value NaN; infinity and NaN come back."""
    if x != x or x == math.inf:
        return x
    if x == 0.0:
        return -math.inf
    if x < 0.0:
        return math.nan
    return to_f32(ln_wide(x))


def limb(index):
    """The 64-bit word of 2 / pi number `index` from the last; zero past the first."""
    return TWO_OVER_PI[3 - index] if index < 4 else 0


def quarter_turns(x):
    """A finite x of 0.5 or more is q quarter turns plus r, with r between -pi/4 and pi/4.
    Returns q modulo 4 and r. On whole numbers: x = m 2^e, and 128 digits of 2 / pi
    chosen by e give x * 2 / pi modulo 4 with 126 digits after the point."""
    word = bits(x)
    m = (word & 0x7FFFFF) | 0x800000
    shift = 130 - ((word >> 23) - 150)
    q, t = divmod(shift, 64)
    window = (limb(q + 1) << 64) | limb(q)
    if t:
        window = (window >> t) | ((limb(q + 2) << (128 - t)) & MASK128)
    turns = (window * m + (1 << 125)) & MASK128
    left = (turns & ((1 << 126) - 1)) - (1 << 125)
    return turns >> 126, math.ldexp(float(left), -126) * HALF_PI


def sine_of_part(r):
    """sin r for r between -pi/4 and pi/4: r (1 - r^2 / 6 (1 - r^2 / 20 (...)))."""
    z = r * r
    total = 1.0
    for n in range(SINE_TERMS, 0, -1):
        total = 1.0 - z * total / (2 * n * (2 * n + 1))
    return r * total


def cosine_of_part(r):
    """cos r for r between -pi/4 and pi/4: 1 - r^2 / 2 (1 - r^2 / 12 (...))."""
    z = r * r
    total = 1.0
    for n in range(COSINE_TERMS, 0, -1):
        total = 1.0 - z * total / ((2 * n - 1) * 2 * n)
    return total


@lru_cache(maxsize=1 << 17)
def sin_cos_of_word(word):
    """The sine and the cosine of the finite float that a 32-bit word is. The oracle asks
    for the sine, then for the cosine of the same angles: the last results are kept, by
    word, because the two zeros are equal and do not have the same sine."""
    x = from_bits(word)
    if abs(x) < 0.5:
        return to_f32(sine_of_part(x)), to_f32(cosine_of_part(x))
    q, r = quarter_turns(abs(x))
    s, c = sine_of_part(r), cosine_of_part(r)
    sine, cosine = ((s, c), (c, -s), (-s, -c), (-c, s))[q]
    return to_f32(-sine if x < 0.0 else sine), to_f32(cosine)


def sin_cos_f32(x):
    """The sine and the cosine of a 32-bit float, each one of the two 32-bit floats around
    the exact value. Infinity and NaN give NaN."""
    if x != x or abs(x) == math.inf:
        return math.nan, math.nan
    return sin_cos_of_word(bits(x))


def sin_f32(x):
    return sin_cos_f32(x)[0]


def cos_f32(x):
    return sin_cos_f32(x)[1]
