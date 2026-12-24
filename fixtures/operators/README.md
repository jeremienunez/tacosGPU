# Expected results of the row operators

[row_operators.tsv](row_operators.tsv) holds what the square root, the exponential and the
four row operators must give on fixed values. The [operators page](../../docs/OPERATORS.md)
defines them. The file is written by a Python [oracle](../../scripts/operator_oracle.py) that
shares no code with the Rust crate, and the Rust tests O01 to O06 must find every word of it.

```sh
python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv
python3 scripts/operator_oracle.py --write fixtures/operators/row_operators.tsv
```

`--check` computes the lines again and refuses a file that differs. The two options
cannot be combined. Do not edit the file by hand.

## Values

A value is the 32-bit word of an IEEE 754 float, as eight hexadecimal digits:
`3f800000` is 1, `80000000` is -0. `nan` stands for any NaN.

A row of values is written in one of two ways:

- its words, separated by commas;
- `draw:<count>:<seed>:<low>:<high>`: `count` values drawn in [low, high). The count is
  decimal; the seed and the two bounds are words.

A drawn value comes from a 32-bit state that starts at the seed. For each value:
`state ^= state << 13`, `state ^= state >> 17`, `state ^= state << 5`, on 32 bits; then
`low + (state >> 8) / 2^24 * (high - low)`, each operation in 32-bit floats. The four
values of `draw:4:9e3779b9:c0800000:40800000` are `bfbbcee8`, `40405caa`, `be08ce20` and
`c07cf8b0`.

An expected row is written as its words when every input row is, and as
`fnv:<16 hexadecimal digits>` when one of them is drawn. That fingerprint starts at
`cbf29ce484222325`; for each result in order it becomes `(state ^ word) * 100000001b3`,
on 64 bits.

## Lines

Fields are separated by tabs. A line that starts with `#` is a comment.

| Line | Fields |
|---|---|
| `sqrt` | value, expected square root |
| `sqrt_sweep` | first word, last word, step, count, fingerprint of the square roots of every word from the first to the last by that step |
| `exp` | value, expected exponential |
| `exp_sweep` | the same fields as `sqrt_sweep`, for the exponential |
| `rms_norm` | name, epsilon, gain, values, expected values |
| `swiglu` | name, gate, up, expected values |
| `softmax` | name, scores, expected probabilities |
| `add` | name, state, update, expected sums |

The file holds 137 lines of results: 38 `sqrt`, 1 `sqrt_sweep`, 59 `exp`, 2 `exp_sweep`,
15 `rms_norm`, 6 `swiglu`, 10 `softmax` and 6 `add`. The widths 128, 2048 and 6144 are
those of the pinned model; 512 and 4096 are context lengths.

The last nine `exp` values and three `rms_norm` cases, `squares_in_32_bits`,
`squares_in_32_bits_width_2048` and `mean_rounded_before_epsilon`, are there because
one choice of the [definitions](../../docs/OPERATORS.md) decides their words: `k` rounded and not cut,
a sum carried at least to r¹²/12!, squares rounded to 32 bits, and a mean rounded to 32
bits before epsilon is added.

Two cases, `product_under_the_smallest_normal` and `quotient_under_the_smallest_normal`,
record what the operators give when an intermediate value falls under the smallest
normal float and loses its digits: a zero for their first value, where the exact result
is 2.38e-7.

## What the oracle checks before writing

Each result is compared with exact arithmetic on fractions, and the oracle stops if one
is further than the distance stated on the operators page. For the sweeps, one value in
16 is compared, and none may give a NaN. The oracle also stops on a result of the wrong
sign, on a result that is not zero where the exact one is, on a missing result, on a tie
that is not rounded to the even float, and on probabilities that are not between 0 and 1
or do not add up to 1 within 2^-22. Where the definitions fix a result exactly, it
requires that value: 1 for the exponential of zero, zero or infinity past the ends of
its range, a zero for a gate at -88.73 or under, a probability of zero for a score more
than 104 under the largest. It prints the largest distances it measured; its
[test](../../scripts/tests/test_operator_oracle.py) pins that line and tries the oracle on
wrong values that it must refuse.
