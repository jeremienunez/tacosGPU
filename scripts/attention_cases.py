"""The values that the oracle of the attention works on.

Heads whose scale is recorded; queries and keys for the shares of one head; queries,
keys and values for the whole operator; and the chain of a model block: normalization
head by head, rotation by the position, attention. 16 heads of queries that share 8
heads of keys and values, of 128 values each, are the shape of the pinned model.
"""
from operator_cases import EPSILON, LARGEST, SMALLEST, Drawn, row
from operator_float32 import from_bits
from position_cases import MODEL

# Sizes of a head. 4, 16 and 64 give a scale that is a power of two; 128 is the model's.
# For 6 and 7 the root of the inverse is another word than the inverse of the root: one
# word over for 6, one word under for 7. 16,777,216 is the largest size that is a 32-bit
# float whatever it is; 17,236,289 is rounded first, and its scale is 1.817 steps away.
HEADS = (1, 2, 3, 4, 6, 7, 16, 64, 100, 128, 256, 16777216, 17236289)

MODEL_HEADS = (16, 8, 128)
# Rows of two values that differ from one head of keys to the other, for three tokens.
TWO_KV_HEADS = row(1.0, 0.0, 0.0, 2.0, 0.5, 0.5, -1.0, 1.0, 0.0, 1.0, 3.0, 0.0)

SHARES = (
    # name, heads, heads of keys, values in a head, head, queries, keys
    ("one_token", 1, 1, 2, 0, row(3.0, -4.0), row(0.5, 0.25)),
    ("same_keys_3_tokens", 1, 1, 2, 0, row(1.0, 2.0), row(0.5, -1.0) * 3),
    ("same_keys_7_tokens", 1, 1, 2, 0, row(1.0, 2.0), row(0.5, -1.0) * 7),
    # Scores that are zeros of both signs: every token takes the same share.
    ("zero_scores", 1, 1, 2, 0, row(1.0, 0.0), [-0.0, 5.0, 0.0, -7.0, 0.0, 0.0]),
    # A head of 4 values has a scale of 1/2: the scaled scores are 0, 1 and 2.
    ("scores_0_1_2", 1, 1, 4, 0, row(2.0, 0.0, 0.0, 0.0),
     row(0.0, 9.0, 9.0, 9.0, 1.0, 9.0, 9.0, 9.0, 2.0, 9.0, 9.0, 9.0)),
    # Products 2^24, 1, -2^24: a 64-bit sum keeps the 1, a 32-bit sum loses it.
    ("sum_kept_in_64_bits", 1, 1, 4, 0, row(4096.0, 1.0, 4096.0, 0.0),
     row(4096.0, 1.0, -4096.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    # Products 2^60, 1, -2^60: added in order, the 1 is lost. Two sums that cancel the
    # large products first would keep it.
    ("additions_in_order", 1, 1, 4, 0, row(2.0 ** 30, 1.0, 2.0 ** 30, 0.0),
     row(2.0 ** 30, 1.0, -(2.0 ** 30), 0.0, 0.0, 0.0, 0.0, 0.0)),
    # Products 2^60, -2^60, 1: from the first one on, the 1 is kept; from the last, lost.
    ("additions_from_the_first", 1, 1, 4, 0, row(2.0 ** 30, 2.0 ** 30, 1.0, 0.0),
     row(2.0 ** 30, -(2.0 ** 30), 1.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    # Products 1, 2^60, -2^60, 1: one by one, the last 1 is kept; two by two, both are lost.
    ("additions_one_by_one", 1, 1, 4, 0, row(1.0, 2.0 ** 30, 2.0 ** 30, 1.0),
     row(1.0, 2.0 ** 30, -(2.0 ** 30), 1.0, 0.0, 0.0, 0.0, 0.0)),
    # 181 apart: the smaller share is exactly zero and the other exactly 1.
    ("far_apart_scores", 1, 1, 2, 0, row(16.0, 0.0), row(8.0, 1.0, -8.0, 1.0)),
    ("largest_scores", 1, 1, 2, 0, row(2.0 ** 63, 0.0), row(2.0 ** 63, 0.0, -(2.0 ** 63), 0.0)),
    # Products under the smallest normal float are rounded to a multiple of 2^-149.
    ("products_under_the_smallest_normal", 1, 1, 2, 0, [SMALLEST, 2.0 ** -75],
     [0.75, 2.0 ** -75, 2.5, -(2.0 ** -74)]),
    # A head of 1 value has a scale of 1: the scaled scores are the keys. The sum of the
    # exponentials is 1.6037541339… and its inverse, in 64 bits, falls exactly halfway
    # between two 32-bit floats: rounded again it is the even one, `3f1fa01e`, where one
    # rounding of the exact inverse would give `3f1fa01f`.
    ("inverse_of_the_sum_rounded_twice", 1, 1, 1, 0, row(1.0), [0.0, from_bits(0xBF012CB6), from_bits(0xC17B68F1)]),
    # Heads 0 and 1 read the first head of keys, heads 2 and 3 the second.
    *((f"two_kv_heads_head_{head}", 4, 2, 2, head, row(1.0, 2.0) * 4, TWO_KV_HEADS) for head in range(4)),
    ("three_values_per_head_head_5", 6, 3, 3, 5, Drawn(18, 0x6C078965, -2.0, 2.0), Drawn(36, 0x9908B0DF, -2.0, 2.0)),
    ("model_head_0", *MODEL_HEADS, 0, Drawn(2048, 0x01234567, -4.0, 4.0), Drawn(9 * 1024, 0x89ABCDEF, -4.0, 4.0)),
    ("model_head_15", *MODEL_HEADS, 15, Drawn(2048, 0x01234567, -4.0, 4.0), Drawn(9 * 1024, 0x89ABCDEF, -4.0, 4.0)),
    ("model_head_7_of_33_tokens", *MODEL_HEADS, 7, Drawn(2048, 0x0F1E2D3C, -1.0, 1.0),
     Drawn(33 * 1024, 0x4B5A6978, -1.0, 1.0)),
)

ATTEND = (
    # name, heads, heads of keys, values in a head, queries, keys, values
    ("one_token", 2, 1, 2, row(1.0, 2.0, 3.0, 4.0), row(5.0, 6.0), row(7.0, -8.0)),
    # 0 + (-0 * 1) is a positive zero: a negative zero comes back positive.
    ("one_token_negative_zero", 1, 1, 2, row(1.0, 1.0), row(1.0, 1.0), [-0.0, 0.0]),
    ("mean_of_two_tokens", 1, 1, 2, row(0.0, 0.0), row(1.0, 2.0, 3.0, 4.0), row(1.0, 2.0, 3.0, 4.0)),
    ("three_equal_shares", 1, 1, 2, row(0.0, 0.0), row(1.0, 2.0) * 3, row(1.0, 2.0, 3.0, 4.0, 5.0, 7.0)),
    ("one_token_takes_all", 1, 1, 2, row(16.0, 0.0), row(-8.0, 1.0, 8.0, 1.0), row(1.0, 2.0, -3.0, 0.1)),
    ("two_kv_heads", 4, 2, 2, row(1.0, 2.0, 1.0, 2.0, 1.0, 2.0, -2.0, 0.5), TWO_KV_HEADS,
     row(1.0, 2.0, 10.0, 20.0, 3.0, 4.0, 30.0, 40.0, 5.0, 7.0, 50.0, 70.0)),
    ("each_head_its_own", 2, 2, 2, row(1.0, 2.0, -2.0, 0.5), TWO_KV_HEADS,
     row(1.0, 2.0, 10.0, 20.0, 3.0, 4.0, 30.0, 40.0, 5.0, 7.0, 50.0, 70.0)),
    ("four_heads_share_one", 4, 1, 2, row(1.0, 2.0, 0.0, 0.0, -2.0, 0.5, 0.25, -1.0),
     row(1.0, 0.0, 0.5, 0.5, 0.0, 1.0), row(1.0, 2.0, 3.0, 4.0, 5.0, 7.0)),
    # Four shares of 1/4. Products 2^24, 1, -2^24, 0: a 64-bit sum keeps the 1.
    ("mix_kept_in_64_bits", 1, 1, 1, row(0.0), row(1.0, 1.0, 1.0, 1.0), row(2.0 ** 26, 4.0, -(2.0 ** 26), 0.0)),
    # Products 2^60, 1, -2^60, 0: added in order, the 1 is lost.
    ("mix_in_order", 1, 1, 1, row(0.0), row(1.0, 1.0, 1.0, 1.0), row(2.0 ** 62, 4.0, -(2.0 ** 62), 0.0)),
    # Products 2^60, -2^60, 1, 0: from the first one on, the 1 is kept; from the last, lost.
    ("mix_from_the_first", 1, 1, 1, row(0.0), row(1.0, 1.0, 1.0, 1.0), row(2.0 ** 62, -(2.0 ** 62), 4.0, 0.0)),
    # Products 1, 2^60, -2^60, 1: one by one, the last 1 is kept; two by two, both are lost.
    ("mix_one_by_one", 1, 1, 1, row(0.0), row(1.0, 1.0, 1.0, 1.0), row(4.0, 2.0 ** 62, -(2.0 ** 62), 4.0)),
    ("largest_values", 1, 1, 1, row(0.0), row(1.0, 1.0), [LARGEST, LARGEST]),
    ("largest_values_of_both_signs", 1, 1, 1, row(1.0), row(1.0, 1.0, -1.0), [LARGEST, -LARGEST, LARGEST]),
    # Half of the smallest float is a tie: the product is rounded to the even multiple.
    ("values_under_the_smallest_normal", 1, 1, 2, row(0.0, 0.0), row(1.0, 1.0, 1.0, 1.0),
     [SMALLEST, 2.0 ** -140, 3 * SMALLEST, -(2.0 ** -139)]),
    ("three_values_per_head", 6, 3, 3, Drawn(18, 0x6C078965, -2.0, 2.0), Drawn(36, 0x9908B0DF, -2.0, 2.0),
     Drawn(36, 0x9D2C5680, -8.0, 8.0)),
    ("model_9_tokens", *MODEL_HEADS, Drawn(2048, 0x01234567, -4.0, 4.0), Drawn(9 * 1024, 0x89ABCDEF, -4.0, 4.0),
     Drawn(9 * 1024, 0x13579BDF, -4.0, 4.0)),
    ("model_small_scores_5_tokens", *MODEL_HEADS, Drawn(2048, 0x0F1E2D3C, -1.0, 1.0),
     Drawn(5 * 1024, 0x4B5A6978, -1.0, 1.0), Drawn(5 * 1024, 0x2468ACE1, -100.0, 100.0)),
)

CHAIN = (
    # name, heads, heads of keys, plan of the positions (head, base, extension), position
    # of the first token, epsilon, gain of the queries, gain of the keys, queries of the
    # last token, keys, values
    ("model_block", 16, 8, MODEL, 0, EPSILON, Drawn(128, 0x5BD1E995, 0.5, 1.5), Drawn(128, 0x27D4EB2F, 0.5, 1.5),
     Drawn(2048, 0x165667B1, -4.0, 4.0), Drawn(5 * 1024, 0xD3A2646C, -4.0, 4.0),
     Drawn(5 * 1024, 0xFD7046C5, -4.0, 4.0)),
    ("model_block_end_of_context", 16, 8, MODEL, 32765, EPSILON, Drawn(128, 0xB55A4F09, 0.5, 1.5),
     Drawn(128, 0x7FEB352D, 0.5, 1.5), Drawn(2048, 0x846CA68B, -4.0, 4.0), Drawn(3 * 1024, 0x9E3779B1, -4.0, 4.0),
     Drawn(3 * 1024, 0x85EBCA77, -4.0, 4.0)),
)
