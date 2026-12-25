"""The values that the oracle of the embedding lookup and the rotary positions works on.

Single values and sweeps for the logarithm, the sine and the cosine; plans and positions
for the tables; rows to rotate; small 1-bit tables to read rows from. The head of 128
values, the base of 1,000,000 and the extension by 4 from a context of 8192 are those of
the pinned model.
"""
import math
from collections import namedtuple

from operator_cases import LARGEST, LARGEST_SUBNORMAL, SMALLEST, SMALLEST_NORMAL, Drawn, Sweep, around, row
from operator_float32 import bits, div, from_bits, mul, to_f32
from position_mirror import PI, Yarn

DrawnBytes = namedtuple("DrawnBytes", "count seed")
MODEL = (128, to_f32(1e6), Yarn(4.0, 8192))
BASE = to_f32(10000.0)

# One choice of the definitions decides the word of each of these. The first two change
# if the sum stops at s^11 / 11. The next two are the only floats that change if ln 2 is
# held in one constant; with the fifth, they are the only three that change if the sum
# is added to the upper part of e ln 2 before the lower part.
LN_PINNED = [from_bits(word) for word in (0x3FA01BE1, 0x3F3506E2, 0x3C413D3A, 0x41178FEB, 0x6F31A8EC)]
LN_VALUES = (
    [0.0, -0.0, SMALLEST, LARGEST_SUBNORMAL, SMALLEST_NORMAL]
    + around(1.0) + around(2.0) + around(0.5) + around(math.e)
    # Where m is halved: the two roots that bound it.
    + around(math.sqrt(2.0)) + around(math.sqrt(0.5))
    + row(4.0, 0.25, 3.0, 10.0, 0.1, 1e4, 1e6, 1e-10, 1e10, 1e-38, 1e38)
    # The two spans of the pinned model: 8192 / (64 pi) and 8192 / (2 pi).
    + [div(8192.0, mul(64.0, PI)), div(8192.0, mul(2.0, PI))]
    + [LARGEST, math.inf, math.nan, -1.0, -SMALLEST, -math.inf]
    + LN_PINNED
)
# Every 16381st word from the smallest positive float to the largest.
LN_SWEEP = Sweep(0x00000001, 0x7F7FFFFF, 16381)

# The eight 32-bit floats closest to a whole number of quarter turns (1.6e-9 away for
# the first, 6.9e-9 for the eighth), then two of the largest floats, 2.3e-8 and 4.6e-8
# away. Continued fractions of pi / 2 over every exponent give them;
# scripts/tests/test_position_oracle.py searches again and expects the first eight.
CLOSEST_TO_A_QUARTER_TURN = [0x6F79BE45, 0x50A3E87F, 0x6FF9BE45, 0x5123E87F, 0x437CE5F1,
                             0x7079BE45, 0x6A1976F1, 0x53B146A6, 0x7EBDCDA0, 0x7F3DCDA0]
# The sine of the first two changes if the sum of the sine stops at r^13 / 13!. The
# third is the only positive float for which the sum of the cosine, stopped at
# r^14 / 14!, gives another word: it is one quarter turn in, and its sine changes.
ANGLES_PINNED = [from_bits(word) for word in (0x401F2100, 0x43E423F5, 0x4ECD11C7)]
ANGLES = (
    [0.0, -0.0, SMALLEST, -SMALLEST, LARGEST_SUBNORMAL, SMALLEST_NORMAL, LARGEST, -LARGEST,
     math.inf, -math.inf, math.nan]
    # 0.5 is where the quarter turns start to be taken away.
    + around(0.5) + around(-0.5)
    + around(math.pi / 4) + around(math.pi / 2) + around(math.pi) + around(3 * math.pi / 2)
    + around(2 * math.pi)
    + row(1.0, -1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 10.0, 100.0, 1000.0, 8191.0, 32767.0, -32767.0)
    + row(1e6, 16777216.0, 4294967296.0, 1e10, 1e20, 1e30)
    + row(1e-30, 1e-10, 1e-5, 2.0 ** -13, 2.0 ** -12, 0.001, 0.1, -0.1, 0.25, 0.4)
    + [from_bits(word) for word in CLOSEST_TO_A_QUARTER_TURN]
    + [-from_bits(CLOSEST_TO_A_QUARTER_TURN[0]), -from_bits(CLOSEST_TO_A_QUARTER_TURN[4])]
    + ANGLES_PINNED
)
# Every 32771st positive word, every 131071st negative one, and every 4079th from 0.5 to
# 65536, where the angles of the first pairs of a context are.
ANGLE_SWEEPS = (
    Sweep(0x00000000, 0x7F7FFFFF, 32771),
    Sweep(0x80000000, 0xFF7FFFFF, 131071),
    Sweep(bits(0.5), bits(65536.0), 4079),
)

TABLES = (
    # name, head, frequency base, extension, positions
    ("plain", 4, BASE, None, (0, 1, 2, 3)),
    ("one_pair", 2, BASE, None, (5,)),
    # The step between pairs is 1 / base: a subnormal float for the largest base.
    ("one_pair_largest_base", 2, LARGEST, None, (7,)),
    # -2 / 6 is not a 32-bit float: the step is the base to the float nearest to it.
    ("head_of_6", 6, BASE, None, (1, 77)),
    ("plain_128", 128, MODEL[1], None, (1, 32767)),
    # 16777217 is not a 32-bit float: the position is rounded first, here to 16777216.
    ("model",) + MODEL + ((0, 1, 2, 17, 100, 4095, 8191, 8192, 32767, 16777217, 4294967295),),
    # 1 / 3 is not a 32-bit float either; the speed changes between pairs 1 and 3.
    ("factor_of_3", 8, BASE, Yarn(3.0, 4096), (1, 1000)),
    ("factor_of_1", 8, BASE, Yarn(1.0, 4096), (0, 9)),
    # Both pairs fall before the first: only pair 0 keeps the full speed.
    ("context_of_1", 8, BASE, Yarn(2.0, 1), (3,)),
    # A head of 8 values has pairs 0 to 3. Both pairs where the speed changes, 5 and 7,
    # are past them: no pair is slowed.
    ("change_past_the_last_pair", 8, BASE, Yarn(2.0, 1 << 26), (3, 40000)),
    ("largest_base", 4, LARGEST, Yarn(4.0, 8192), (1, 4294967295)),
    ("base_just_over_1", 4, from_bits(0x3F800001), None, (1, 1000)),
    # The largest factor that is accepted: the slower speed is a subnormal float.
    ("largest_factor", 8, BASE, Yarn(from_bits(0x7F7FFFFC), 8192), (1, 4294967295)),
    # The first pair where the speed changes, 21, is over the bound that the second is
    # held at, head - 1 = 7: no pair is slowed.
    ("change_past_every_pair", 8, to_f32(2.0), Yarn(2.0, 8192), (3,)),
    # The second pair would be 22. It is held at head - 1 = 7, the bound of the reference
    # runtime, though the last pair is 3: pairs 2 and 3 are mixed over the pairs 1 to 7.
    ("second_pair_held_at_head_minus_1", 8, to_f32(2.0), Yarn(2.0, 256), (3,)),
    # With w = 1 + 0.1 ln 12, the magnitude w * (1 / w) * w is one word under w.
    ("magnitude_in_three_steps", 8, BASE, Yarn(12.0, 4096), (0, 5)),
)

# For these positions of the model, the cosine and the sine of these pairs are also
# written out: the first pair, the two around each pair where the speed changes, the last.
MODEL_PAIRS_AT, MODEL_PAIRS = (1, 32767), (0, 17, 18, 33, 34, 63)

ROTATE = (
    # name, head, frequency base, extension, position, values
    ("plain", 4, BASE, None, 1, row(1.0, 2.0, 3.0, 4.0)),
    ("two_rows", 4, BASE, None, 2, row(1.0, 2.0, 3.0, 4.0, -0.5, 0.25, 8.0, -16.0)),
    ("model_position_0", *MODEL, 0, Drawn(128, 0x7F4A7C15, -4.0, 4.0)),
    ("model_queries_16_heads", *MODEL, 100, Drawn(2048, 0x94D049BB, -4.0, 4.0)),
    ("model_keys_8_heads", *MODEL, 32767, Drawn(1024, 0xBF58476D, -4.0, 4.0)),
    ("plain_128_16_heads", 128, MODEL[1], None, 8191, Drawn(2048, 0x2545F491, -4.0, 4.0)),
)

ROTATE_WITH = (
    # name, table (a cosine and a sine for each pair), values
    ("no_turn", row(1.0, 0.0), row(3.0, -4.0)),
    # A negative zero can come back positive: -0 - (-4 * 0) is -0 + 0.
    ("no_turn_signed_zeros", row(1.0, 0.0, 1.0, 0.0, 1.0, 0.0), [-0.0, -0.0, 0.0] + row(-4.0, 4.0, -0.0)),
    ("quarter_turn", row(0.0, 1.0), row(3.0, -4.0)),
    ("half_turn", row(-1.0, 0.0), row(3.0, -4.0)),
    ("zero_table", row(0.0, 0.0), row(3.0, -4.0)),
    ("products_that_cancel", row(0.6, 0.8), row(4.0, 3.0)),
    ("a_tie_in_each_product", row(1.5, 1.5), [from_bits(0x3F800001), from_bits(0x3F800003)]),
    # Products under the smallest normal float are rounded to a multiple of 2^-149.
    ("products_under_the_smallest_normal", row(0.5, 0.75), [SMALLEST, from_bits(3)]),
    ("largest_floats", row(0.5, 0.5), [LARGEST, -LARGEST]),
    ("largest_magnitude", [LARGEST, 0.0], row(1.0, -1.0)),
)

# A table of `rows` rows of `cols` values is rows * cols / 128 blocks of 18 bytes: a
# 16-bit scale, then 128 bits. 0x3C00 is 1, 0xC000 is -2, 0x0001 the smallest scale.
SIGNS = bytes(range(1, 17))
ONE_BLOCK_ROWS = (bytes.fromhex("003c") + SIGNS + bytes.fromhex("00c0") + SIGNS[::-1]
                  + bytes.fromhex("0100") + bytes(16) + bytes.fromhex("0080") + b"\xff" * 16
                  + bytes.fromhex("ff7b") + b"\x55" * 16)
EMBEDDING = (
    # name, rows, cols, table, tokens
    ("each_row_once", 5, 128, ONE_BLOCK_ROWS, (0, 1, 2, 3, 4)),
    ("last_row_first_and_twice", 5, 128, ONE_BLOCK_ROWS, (4, 4, 0)),
    ("single_token", 5, 128, ONE_BLOCK_ROWS, (2,)),
    ("width_2048", 6, 2048, DrawnBytes(6 * 16 * 18, 0x3C6EF372), (5, 0, 3, 3)),
)
