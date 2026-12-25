# Expected results of the grouped-query attention

[grouped_attention.tsv](grouped_attention.tsv) holds what the scale of the scores, the shares
of one head, the attention and the chain of a model block must give on fixed values.
The [attention page](../../docs/ATTENTION.md) defines them. The file is written by a Python
[oracle](../../scripts/attention_oracle.py) that shares no code with the Rust crate, and the
Rust tests C01 to C05 must find every word of it.

```sh
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/attention_oracle.py --write fixtures/attention/grouped_attention.tsv
```

`--check` computes the lines again and refuses a file that differs. The two options
cannot be combined. Do not edit the file by hand.

## Values

Values, drawn rows and fingerprints are written as in the
[fixture of the row operators](../operators/README.md): a value is the 32-bit word of a float,
`draw:<count>:<seed>:<low>:<high>` is a row of drawn values, and
`fnv:<16 hexadecimal digits>` is the fingerprint of a result when one of the given rows
is drawn.

A shape is written in three fields: the number of heads of queries, the number of heads
of keys and values that they share, and the number of values of a head.

The queries are one row: the heads of one token side by side. The keys are one row per
visible token, one after the other, each of all the heads of keys; the values are laid
out the same way. The number of visible tokens is the length of the keys divided by the
length of one of their rows.

## Lines

Fields are separated by tabs. A line that starts with `#` is a comment.

| Line | Fields |
|---|---|
| `scale` | values of a head, expected scale of the scores |
| `shares` | name, shape, head of queries, queries, keys, expected shares: one per visible token |
| `attend` | name, shape, queries, keys, values, expected result: one row as long as the queries |
| `chain` | name, heads of queries, heads of keys and values, plan of the positions as in the [fixture of the positions](../positions/README.md) (its first field is also the number of values of a head), position of the first token, epsilon, gain of the queries, gain of the keys, queries of the last token, keys, values, expected result |

For a `chain` line the keys and the queries are first normalized head by head with
their gain and the epsilon, then turned by the position of their token; the first row
of keys is at the first position, and the queries are at the position of the last row.
The values are used as they are.

The file holds 54 lines of results: 13 `scale`, 21 `shares`, 18 `attend` and 2 `chain`.
The 21 `shares` lines hold 101 shares, and the 18 `attend` lines 4,154 values.

16 heads of queries on 8 heads of keys and values, of 128 values each, are the shape of
the pinned model; a base of 1,000,000 (`49742400`), an extension by 4 from a context of
8192 and an epsilon of 1e-6 (`358637bd`) are its positions and its normalization.

Some lines are there for one reason:

- the heads of 6 and 7 values have a scale, `3ed105eb` and `3ec18490`, that the root of
  the inverse would not give: it is one word over for 6 and one word under for 7. For
  the ten other heads up to 16,777,216 values both orders give the same word;
- the head of 17,236,289 values is past the largest size that is always a 32-bit float:
  it is rounded to 17,236,288 first, and its scale, `397c915f`, is 1.817 steps from the
  exact one, where at most 1.5 are stated up to 16,777,216;
- `sum_kept_in_64_bits` and `mix_kept_in_64_bits` have the products 2^24, 1 and -2^24:
  a sum kept in 32 bits would lose the 1;
- `additions_in_order` and `mix_in_order` have the products 2^60, 1 and -2^60: added in
  order, the 1 is lost, and a sum that would cancel the large products first would keep
  it;
- `additions_from_the_first` and `mix_from_the_first` have the products 2^60, -2^60 and
  1: added from the last one on, the 1 would be lost;
- `additions_one_by_one` and `mix_one_by_one` have the products 1, 2^60, -2^60 and 1:
  added two by two, both 1 would be lost;
- `inverse_of_the_sum_rounded_twice` has scaled scores of 0, `bf012cb6` and `c17b68f1`.
  The inverse of the sum of their exponentials, in 64 bits, is exactly halfway between
  two 32-bit floats and goes to the even one, `3f1fa01e`; one rounding of the exact
  inverse would give `3f1fa01f`;
- `zero_scores` has scores that are zeros of both signs, and `one_token_negative_zero`
  a value of minus zero, which comes back as a positive zero;
- `far_apart_scores` and `largest_scores` give a share of exactly 1 and one of exactly
  zero; `one_token_takes_all` then gives the values of one token;
- `products_under_the_smallest_normal` and `values_under_the_smallest_normal` have
  products that are rounded to a multiple of 2^-149, one of them on a tie;
- `largest_values` and `largest_values_of_both_signs` mix the largest float;
- the four `two_kv_heads_head_…` lines, `two_kv_heads`, `each_head_its_own` and
  `four_heads_share_one` say which head of keys and values each head of queries reads;
- `three_values_per_head…` has a head of an odd number of values and three heads of
  keys;
- `model_block_end_of_context` ends at position 32767, the last one of the context that
  the pinned model is used with.

## What the oracle checks before writing

The scale must be the word that a correctly rounded square root, then its inverse, give
on fractions, and lie within 1.5 steps of the exact value for a head of up to 16,777,216
values. Every score, every share and
every value of a result must be the word that the same operations give on fractions,
each one rounded on whole numbers by the oracle's own rounding, to 32 bits for a
product and to 64 bits for a sum; a product or a sum that leaves the 32-bit range stops
the oracle. Each exponential that the shares are built from goes through the check of
the [first oracle](../../scripts/operator_exact.py), and so does each row of shares. A head of
queries must have read the head of keys and values `head × heads of keys / heads`,
rounded down: the oracle computes it by another formula than the second writing does.
Each sum of products must be within its stated distance of the exact sum, and each
value of a result must lie among the values that it mixes, within the stated slack. In
a `chain` line each normalization and each rotation goes through the check of its own
oracle first. The oracle also stops on a result of the wrong length. It prints the
largest distances it measured; its [test](../../scripts/tests/test_attention_oracle.py) pins that
line and tries the oracle on wrong values that it must refuse.
