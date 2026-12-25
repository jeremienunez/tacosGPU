# Operators of the reference path

The operators of a model block, in 32-bit floats, one value at a time. This is the
simple and slow path that faster code will be compared with: nothing here is
vectorized, and no speed is claimed.

This first slice of TG-004 holds the four operators that act on one row of values, and
the two elementary functions they need. The embedding lookup and the rotary positions
have [their own page](POSITIONS.md), and so has the [attention](ATTENTION.md).

| Function | What it does |
|---|---|
| `sqrt_f32` | square root |
| `exp_f32` | exponential |
| `rms_norm_f32` | divides each row by the root of its mean square, times a gain |
| `swiglu_f32` | gated activation of the feed-forward: `gate / (1 + exp(-gate)) * up` |
| `softmax_f32` | turns scores into probabilities that add up to 1 |
| `add_f32` | adds an update to a state: the residual connection |

They are in [elementary/](../crates/tacosgpu-core/src/elementary/) and [operators/](../crates/tacosgpu-core/src/operators/).
The four operators work in place: they overwrite their first row and need no second
buffer. A caller that must keep the input copies it first.

## Why the crate has its own square root and exponential

The core is built without the standard library, and Rust has neither function without
it: `f32::sqrt` and `f32::exp` do not compile in a `no_std` crate, on Rust 1.81 or 1.95.
Taking them from a dependency would break the rule of a dependency-free core, and the
result would then change with the mathematical library of each platform.

## The same words on every machine

Each function uses only additions, subtractions, products and divisions of IEEE 754
floats, and whole-number operations, in a fixed order. IEEE 754 defines the result of
each of these to the last bit. The same input words therefore give the same output
words on x86-64, ARM64 and WASM32, and the [fixture](../fixtures/operators/README.md) records words,
not approximate values.

The [reference runtime](REFERENCE.md) does not have this property: its logits differ between
x86-64 and ARM64.

## Definitions

Written so that a second person can compute the same words. `f32` is a 32-bit float,
`f64` a 64-bit one.

**Square root.** Correctly rounded: the 32-bit float nearest to the exact root. It is
computed on whole numbers: the digits of the value are shifted to a whole number of 49
or 50 bits, whose whole root has 25 bits and is found bit by bit; the last of these bits
rounds the 24 others. A
negative value gives NaN; zero, minus zero, infinity and NaN come back unchanged.

**Exponential.** For `x` between -104 and 89:

1. `k` is `x * 1.4426950408889634` in `f64`, rounded to the nearest whole number, halves
   away from zero. The constant is 1 / ln 2.
2. `r = (x - k * LN2_HIGH) - k * LN2_LOW` in `f64`, where the two constants add up to
   ln 2: `0.6931471803691238` and `1.9082149292705877e-10`.
3. `sum = 1`, then for `n` from 13 down to 1: `sum = 1 + r * sum / n`, in `f64`. This is
   1 + r + r²/2 + … + r¹³/13!.
4. The result is `sum * 2^k`, rounded once to `f32`.

Over 89 the result is infinity, under -104 it is zero, and NaN gives NaN.

**RMS normalization.** The values are consecutive rows of as many values as the gain:
one row of 2048 for a block of the pinned model, 16 rows of 128 for its heads. For each
row of `n` values:

1. `sum` is an `f64`. Each `x * x` is computed in `f32` and added to it, in order.
2. `mean = sum / n`, rounded to `f32`.
3. `level = mean + epsilon` and `scale = 1 / sqrt_f32(level)`, in `f32`.
4. Each value becomes `x * scale * gain`, in `f32`, in that order.

This is the scalar code of the reference runtime, operation for operation.

**Gated activation.** Each value becomes `gate / (1 + exp_f32(-gate)) * up`, in `f32`, in
that order.

**Softmax.** `max` is the largest score. Each score becomes `exp_f32(score - max)`, and
these are added in an `f64` sum, in order. Each is then multiplied by `1 / sum` rounded
to `f32`: the inverse is computed in `f64` first, so it is rounded twice. A case of the
[attention](ATTENTION.md) fixes that choice.

**Addition.** Each value becomes `state + update`, in `f32`.

## How close to exact arithmetic

A step is the gap between two neighbouring 32-bit floats at the size of the exact
result (ulp). The [oracle](../scripts/operator_oracle.py) stops if one of its values is further than
stated. The third column is the largest distance it measured.

| Function | Stated | Measured | Where it holds |
|---|---|---|---|
| square root | the nearest float | 0.500 step | every positive float |
| exponential | under 1 step: one of the two floats around the exact value | 0.500 step | every float |
| RMS normalization | 6 steps | 2.397 steps | mean square plus epsilon at least 2^-100, and `x * scale` at least 2^-125 in size |
| gated activation | 5 steps | 2.210 steps | gate at least -88, and `gate / (1 + exp(-gate))` at least 2^-125 in size |
| softmax | relative distance (6 + \|score - max\| + ln n) × 2^-24, n scores | 0.708 of it | score at most 87 under the largest, result not subnormal |
| addition | the nearest float | 0.500 step | every finite sum |

Under 2^-126, about 1.2e-38, the floats are subnormal and their step no longer shrinks:
it is 2^-149. A result of that size is counted in those steps.

These distances are checked on the values of the oracle. They are not proved for every
input. The oracle compares 38 square roots and 59 exponentials one by one, one value in
16 of the sweeps of 261,152 and 272,875 words, and every value of its 37 cases of rows.
It also stops on a result of the wrong sign, on a result that is not zero where the
exact one is, on a NaN where a number is expected, on a missing result, on a sum that
is halfway between two floats and not rounded to the even one, and on probabilities that
are not between 0 and 1 or do not add up to 1 within 2^-22.

Where the definitions fix a result exactly, the oracle requires that value and no
distance is allowed: 1 for the exponential of zero; zero under -104 and infinity over 89;
a zero for a gate at -88.73 or under, where `exp_f32(-gate)` is infinite; a probability
of zero for a score more than 104 under the largest, where the exponential is zero.

Outside the ranges of the last column the result is still the same on every machine,
and the fixture records it. What is stated there:

- **An intermediate value that falls under the smallest normal float loses its digits.**
  The normalization computes `x * scale`, rounds it to 32 bits, then multiplies by the
  gain; the activation does the same with `gate / (1 + exp(-gate))` and the other value.
  Under 2^-125 that intermediate value is rounded to a multiple of 2^-149 and can be
  wrong by 2^-150, whatever its own size. The result is then within the stated steps
  plus 2^-150 times the size of the gain, or of the other value. With the smallest
  float as value, the largest as gain and an epsilon of 4, the product is rounded to
  zero and the result is 0, where the exact result is 2.38e-7: 16,777,215 steps away.
  The order is kept because it is the one of the scalar code of the reference runtime;
- a mean square plus epsilon under 2^-100 has no stated distance: the 32-bit squares
  have lost their digits. A value of zero still gives a zero, and every result has the
  sign of the exact one;
- a gate under -88 gives a result closer to zero than 2^-120 times the other value, and
  a zero at -88.73 and under;
- a score more than 87 under the largest gives a probability under 2^-125, about
  2.4e-38;
- the probabilities of a row add up to 1 within 2^-22.

## What is refused

The four operators refuse a bad value with an error of the crate.

Before anything is written, with the values left as they were, also when the bad value
is in a later row than valid ones:

| Error | Cause |
|---|---|
| `InvalidLength` | no value; rows of different lengths; values that are not whole rows of the gain |
| `InvalidEpsilon` | an epsilon that is negative, infinite or NaN |
| `InvalidScale` | a gain that is infinite or NaN |
| `NonFiniteInput` | a value that is infinite or NaN |

They are looked for in that order. Once computing has started:

| Error | Cause |
|---|---|
| `NonFiniteOutput` | a result that is infinite or NaN; for the normalization, a mean square plus epsilon that is zero or over the 32-bit range |

The values may then be partly overwritten and are to be discarded. Softmax has no such
case: its results are between 0 and 1.

## How it is checked

- Scenarios O01 to O07 of [operators.feature](../features/operators.feature), in
  [tests/operators.rs](../crates/tacosgpu-core/tests/operators.rs): every word of the fixture, the square
  root against the processor's own on 1,049,091 floats, every refusal.
- The Python oracle writes the operators a second time from this page, with no Rust
  code, and checks each result against exact arithmetic on fractions.
  [Its test](../scripts/tests/test_operator_oracle.py) gives it wrong values that it must refuse.
- Some values are in the fixture because one choice of the definitions decides their
  words, and a sweep would miss them. Seven exponentials change if `k` is cut toward zero
  instead of rounded, and two change if the sum stops at r¹¹/11!. Two cases of
  normalization change if the squares are kept in 64 bits, and one if epsilon is added
  to a mean still in 64 bits. The test of the oracle computes each of these other ways
  and requires other words; the Rust test does it for the normalization.

```sh
python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv
python3 scripts/tests/test_operator_oracle.py
cargo test --locked --offline -p tacosgpu-core --test operators
```

## Limits

- No model file is read here. Whether these operators, put together, give the logits of
  the pinned model is the subject of TG-006, with its own thresholds.
- The reference runtime computes its exponentials with vector approximations that differ
  between processors. These functions do not reproduce them, and a result can differ
  from the runtime's in its last digits.
- The square root works bit by bit and the exponential divides 13 times. That is slow,
  on purpose simple, and not measured.
- Three choices of the exponential are margins that no test can see: the last term of
  the sum, r¹³/13!, ln 2 held in two constants instead of one, and which whole number is
  taken for `k` when `x / ln 2` is near a half. Complete passes over the floats between
  -104.5 and 89.5, made once and written in the
  [validation record](../icm/runs/s2-row-operators/03-validation.md), found no result that any of them changes.
