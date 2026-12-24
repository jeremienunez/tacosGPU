"""The embedding lookup and the rotary positions, written a second time.

Each function follows docs/POSITIONS.md operation for operation, in Python, with the
32-bit arithmetic of operator_float32.py and the functions of position_elementary.py.
It shares no code with the Rust crate: the fixture that the Rust tests read is written
from here.
"""
import math
import struct
from collections import namedtuple

from operator_float32 import add, div, mul, sub, to_f32
from operator_mirror import Refused, exp_wide, is_finite, require_finite
from position_elementary import ln_f32, ln_wide, sin_cos_f32

PI = to_f32(math.pi)
TENTH = to_f32(0.1)
THOUSANDTH = to_f32(0.001)
# How many turns over the trained context a pair makes where the correction of the
# extended positions (YaRN) starts and where it ends.
FAST_TURNS, SLOW_TURNS = 32.0, 1.0
BLOCK_BYTES, BLOCK_WEIGHTS = 18, 128

Yarn = namedtuple("Yarn", "factor original_context")
# ramp: None without extension, or the pairs (low, high) between which the speed changes.
Plan = namedtuple("Plan", "head theta_scale freq_scale ramp magnitude")


def correction_pair(head, context, turns, freq_base):
    """The pair that makes `turns` turns over the trained context, before it is made whole."""
    span = div(to_f32(float(context)), mul(mul(turns, 2.0), PI))
    return div(mul(to_f32(float(head)), ln_f32(span)), mul(2.0, ln_f32(freq_base)))


def plan(head, freq_base, scaling=None):
    """What a model fixes: the step from one pair to the next, and for extended positions
    the slower speed, the pairs where the speed changes and the magnitude."""
    if head == 0 or head % 2:
        raise Refused("InvalidShape")
    if not (is_finite(freq_base) and freq_base > 1.0):
        raise Refused("InvalidFrequency")
    if scaling is not None:
        # 1 / (1 / factor) is infinite for the three largest floats, and for infinity.
        if not (scaling.factor >= 1.0 and is_finite(div(1.0, div(1.0, scaling.factor)))):
            raise Refused("InvalidScale")
        if scaling.original_context == 0:
            raise Refused("InvalidShape")
    exponent = div(-2.0, to_f32(float(head)))
    theta_scale = to_f32(exp_wide(exponent * ln_wide(freq_base)))
    if scaling is None:
        return Plan(head, theta_scale, 1.0, None, 1.0)
    freq_scale = div(1.0, scaling.factor)
    start = float(math.floor(correction_pair(head, scaling.original_context, FAST_TURNS, freq_base)))
    end = float(math.ceil(correction_pair(head, scaling.original_context, SLOW_TURNS, freq_base)))
    low = 0.0 if 0.0 > start else start
    last = to_f32(float(head - 1))
    high = last if last < end else end
    # The magnitude, as the reference runtime reaches it: w, times 1 / w, times w.
    stretch = div(1.0, freq_scale)
    w = add(1.0, mul(TENTH, ln_f32(stretch)))
    first = 1.0 if stretch <= 1.0 else add(mul(TENTH, ln_f32(stretch)), 1.0)
    return Plan(head, theta_scale, freq_scale, (low, high), mul(mul(first, div(1.0, w)), w))


def angle(rotary, pair, extrapolated):
    """The angle of one pair: the full speed, the slower one, or a mix between the two."""
    interpolated = mul(rotary.freq_scale, extrapolated)
    if rotary.ramp is None:
        return interpolated
    low, high = rotary.ramp
    width = sub(high, low)
    y = div(sub(to_f32(float(pair)), low), THOUSANDTH if THOUSANDTH > width else width)
    y = 0.0 if 0.0 > y else y
    mix = sub(1.0, 1.0 if 1.0 < y else y)
    return add(mul(interpolated, sub(1.0, mix)), mul(extrapolated, mix))


def angles(rotary, position):
    """The angle of each pair at one position: the position, rounded to 32 bits, then
    multiplied by the step from one pair to the next."""
    theta = to_f32(float(position))
    result = []
    for pair in range(rotary.head // 2):
        result.append(angle(rotary, pair, theta))
        theta = mul(theta, rotary.theta_scale)
    return result


def table(rotary, position):
    """For one position: the cosine and the sine of each pair, times the magnitude."""
    entries = []
    for sine, cosine in map(sin_cos_f32, angles(rotary, position)):
        entries += [mul(cosine, rotary.magnitude), mul(sine, rotary.magnitude)]
    return entries


def rotate(values, entries):
    """Each row of len(entries) values: value j and value j + half turn together."""
    if not entries or len(entries) % 2 or not values or len(values) % len(entries):
        raise Refused("InvalidLength")
    require_finite(entries, "InvalidScale")
    require_finite(values, "NonFiniteInput")
    half = len(entries) // 2
    result = list(values)
    for start in range(0, len(values), len(entries)):
        for j in range(half):
            cosine, sine = entries[2 * j], entries[2 * j + 1]
            x0, x1 = values[start + j], values[start + j + half]
            result[start + j] = sub(mul(x0, cosine), mul(x1, sine))
            result[start + j + half] = add(mul(x0, sine), mul(x1, cosine))
    require_finite(result, "NonFiniteOutput")
    return result


def embedding(rows, payload, tokens):
    """The rows of a 1-bit table that the tokens name, one after the other. A block is a
    16-bit scale and 128 bits: a bit set gives the scale, a bit clear its opposite."""
    if not tokens:
        raise Refused("InvalidLength")
    if any(token >= rows for token in tokens):
        raise Refused("RowOutOfRange")
    stride = len(payload) // rows
    result = []
    for token in tokens:
        row = payload[token * stride:(token + 1) * stride]
        for start in range(0, stride, BLOCK_BYTES):
            scale = struct.unpack("<e", row[start:start + 2])[0]
            signs = row[start + 2:start + BLOCK_BYTES]
            result += [scale if signs[i // 8] >> (i % 8) & 1 else -scale for i in range(BLOCK_WEIGHTS)]
    return result
