# Embedding lookup and rotary positions

The second slice of TG-004. A model starts from one row of numbers per token, read from
its embedding table. Each block must then know where each token is in the text: this
family of models says it by turning the queries and the keys of the attention by an
angle that grows with the position (RoPE). This page defines both, and the three
elementary functions they need. Like the [row operators](OPERATORS.md), this is the
simple and slow path: nothing is vectorized, and no speed is claimed.

| Function | What it does |
|---|---|
| `ln_f32` | natural logarithm |
| `sin_f32`, `cos_f32` | sine and cosine |
| `RotaryPositions::new` | the plan: what a model fixes about its positions |
| `RotaryPositions::write_table` | for one position, a cosine and a sine for each pair of values of a head |
| `rope_f32` | turns queries or keys by the table of their position |
| `embedding_f32` | copies the rows of the embedding table that a list of tokens names |

They are in [elementary/](../crates/tacosgpu-core/src/elementary/), [positions/](../crates/tacosgpu-core/src/positions/)
and [operators/](../crates/tacosgpu-core/src/operators/). The attention itself has [its own page](ATTENTION.md).

## In plain words

A head holds an even number of values, 128 for the pinned model. They are taken two by
two: value `j` with value `j + 64`. Each pair is a point on a plane, and the rotation
turns it around the centre. Pair 0 turns by one radian per position; each next pair
turns slower than the one before, by a fixed ratio: the step between pairs.

The pinned model was trained with texts of 8192 tokens and is used up to 32768. Its
file asks for extended positions (YaRN, factor 4): the slow pairs turn four times
slower, so that they stay within the angles seen in training; the fast pairs keep their
speed; between the two the speed is a mix. Every cosine and sine is also multiplied by
a magnitude a little over 1.

## The plan of the pinned model

Its [metadata](MODEL.md) give a head of 128 values, a frequency base of 1,000,000, the YaRN
extension with a factor of 4 and a trained context of 8192. The plan is then:

| Part | Value | Word |
|---|---|---|
| step between pairs | 0.8058422 | `3f4e4bac` |
| slower speed | 0.25 | `3e800000` |
| pairs where the speed changes | from 17 to 34 | |
| magnitude | 1.1386294 | `3f91be9c` |

Pairs 0 to 17 keep their full speed, pairs 34 to 63 turn four times slower, and pairs
18 to 33 are a mix.

## Why the crate has its own logarithm, sine and cosine

For the same two reasons as its [square root and exponential](OPERATORS.md): Rust has none of
them without the standard library, and the C library of each platform gives its own
last digits. These use only additions, subtractions, products and divisions of IEEE 754
floats, conversions between them, and whole-number operations, in a fixed order. The
same input words give the same output words on x86-64, ARM64 and WASM32.

## Definitions

Written so that a second person can compute the same words. `f32` is a 32-bit float,
`f64` a 64-bit one. `LN2_HIGH` and `LN2_LOW` are the two constants of the
[exponential](OPERATORS.md): `0.6931471803691238` and `1.9082149292705877e-10`.

**Logarithm.** For a positive finite `x`, taken as an `f64`:

1. `x = m × 2^e`, with `m` from 1 to under 2. If `m` is over the root of 2,
   `1.4142135623730951`, it is halved and `e` raised by 1.
2. `s = (m - 1) / (m + 1)` and `z = s * s`.
3. `sum = 0`, then for `n` from 12 down to 0: `sum = 1 / (2n + 1) + z * sum`. This is
   1 + s²/3 + … + s²⁴/25.
4. The result is `e * LN2_HIGH + (2 * s * sum + e * LN2_LOW)`, rounded once to `f32`.

Zero and minus zero give minus infinity, a negative value gives NaN, infinity and NaN
come back unchanged.

**Sine and cosine of a part of a turn.** For `r` between -π/4 and π/4, in `f64`, with
`z = r * r`:

- sine: `sum = 1`, then for `n` from 9 down to 1: `sum = 1 - z * sum / (2n (2n + 1))`.
  The sine is `r * sum`: r - r³/3! + … - r¹⁹/19!.
- cosine: `sum = 1`, then for `n` from 10 down to 1: `sum = 1 - z * sum / ((2n - 1) 2n)`.
  The cosine is `sum`: 1 - r²/2! + … + r²⁰/20!.

**Sine and cosine.** For a finite `x`:

1. Under 0.5 in size, `r` is `x` itself and the two results are the sine and the cosine
   of that part, each rounded once to `f32`.
2. Otherwise the size of `x` is `m × 2^e`, with `m` a whole number of 24 binary digits
   and `e` from -24 to 104. The quarter turns are counted on whole numbers:
   - `W` is the whole part of `2/π × 2^(126 + e)`, modulo 2^128. It is read from the
     first 256 binary digits of 2/π: `a2f9836e4e441529`, `fc2757d1f534ddc0`,
     `db6295993c439041`, `fe5163abdebbc561`.
   - `T = (W * m + 2^125)` modulo 2^128. This is `x × 2/π` modulo 4, with 126 digits
     after the point, plus one half.
   - `q` is the two upper digits of `T`: the nearest whole number of quarter turns,
     modulo 4. `left` is the 126 lower digits of `T`, minus 2^125.
   - `r = left * 2^-126 * 1.5707963267948966`, in `f64`, in that order.
3. With `s` and `c` the sine and the cosine of the part `r`, the sine and the cosine of
   the size of `x` are `s, c` for `q = 0`; `c, -s` for 1; `-s, -c` for 2; `-c, s` for 3.
4. The sine changes sign for a negative `x`. Each result is rounded once to `f32`.

Infinity and NaN give NaN for both.

**Plan.** From the number of values of a head, the frequency base, and the extension:

1. `exponent = -2 / head`, in `f32`.
2. The step between pairs is the base to that power, `exp(exponent * ln(base))`: the
   logarithm above and the [exponential](OPERATORS.md), kept in `f64` from one to the other
   and rounded to `f32` once, at the end.
3. Without extension the slower speed is 1, the magnitude is 1 and no pair is named.
4. With YaRN, a factor and a trained context:
   - the slower speed is `1 / factor`, in `f32`;
   - for 32 turns and for 1 turn: `span = context / (turns * 2 * π)`, then
     `pair = head * ln_f32(span) / (2 * ln_f32(base))`, in `f32`, with π as `40490fdb`;
   - the speed changes from pair `low`, the whole number under the pair of 32 turns and
     not under 0, to pair `high`, the whole number over the pair of 1 turn and not over
     `head - 1`. That bound is the one of the reference runtime; the last pair of a
     head is `head / 2 - 1`, so `high` can be past it;
   - with `stretch = 1 / speed`, `w = 1 + 0.1 * ln_f32(stretch)` and `first` equal to 1
     for a stretch of 1 or under and to `0.1 * ln_f32(stretch) + 1` otherwise, the
     magnitude is `first * (1 / w) * w`, in `f32`, in that order; 0.1 is `3dcccccd`.

For the pinned model the two pairs are 17.17 and 33.23 before they are made whole.
The three steps of the magnitude are those of the reference runtime; they give `w`
itself for the pinned model, and one word under `w` for a factor of 12.

**Table of one position.** `full` starts as the position, rounded to `f32`. For each
pair in order:

1. `slower = speed * full`. Without extension this is the angle.
2. With an extension: `y = (pair - low) / max(0.001, high - low)`, brought back between
   0 and 1; `mix = 1 - y`; the angle is `slower * (1 - mix) + full * mix`. All in `f32`,
   in that order; 0.001 is `3a83126f`.
3. The table receives the cosine of the angle times the magnitude, then its sine times
   the magnitude.
4. `full` is multiplied by the step, for the next pair.

A pair up to `low` has a mix of exactly 1 and the full angle; a pair from `high` on, if
it is past `low`, has a mix of exactly 0 and the slower angle. When `low` is not under
`high`, which happens when the two pairs fall before the first one or past the last,
the speed changes at once: the pairs up to `low` keep the full angle, and the pairs
after it, if there are any, have the slower one.

The same table serves every head and every block. The caller owns it: a table of
`head` values per position.

**Rotation.** The values are consecutive rows of as many values as the table: one row
per head. With `half` the number of pairs, for each `j` under `half`:
`x0 = row[j]`, `x1 = row[j + half]`, and the table gives `cos` and `sin` for that pair.

- `row[j]` becomes `x0 * cos - x1 * sin`;
- `row[j + half]` becomes `x0 * sin + x1 * cos`.

Each product is rounded to `f32`, then the sum or the difference. It works in place.

**Embedding lookup.** For each token in order, the row of the [1-bit table](FORMAT.md) with
that number is decoded into the output: each value is the scale of its block of 128, or
its opposite, as its bit says. No scale is applied to the rows.

These are the operations of the scalar code of the reference runtime for this family of
models, at its pinned commit: the pairing of `j` with `j + half`, the two turn counts 32
and 1, the magnitude reached in three steps. Its logarithm, power, sine and cosine are
those of the C library, and are replaced here.

## How close to exact arithmetic

A step is the gap between two neighbouring 32-bit floats at the size of the exact
result (ulp). The [oracle](../scripts/position_oracle.py) stops if one of its values is further than
stated. The third column is the largest distance it measured.

| Result | Stated | Measured | Where it holds |
|---|---|---|---|
| logarithm | under 1 step: one of the two floats around the exact value | 0.500 step | every positive float |
| sine, cosine | under 1 step | 0.500 step | every finite float |
| step between pairs | under 1 step of the base to the power `exponent` | 0.446 step | every plan |
| magnitude | 4 steps of 1 + ln(factor) / 10 | 0.780 step | a factor over 1 |
| angle of a pair | relative distance (3 × pair + 8) × 2^-24 | 0.229 of it | slower speed and slower angle of at least 2^-126 |
| entry of a table | 3 steps of the magnitude times the cosine or sine of its angle | 1.044 steps | every table |
| rotated value | 3 × 2^-24 × (\|x0 cos\| + \|x1 sin\|) + 2^-148 | 0.586 of it | every finite result |
| embedding row | exact | | every table |

The angle of a pair is compared with the position times the exact step to the power of
the pair, times the exact share of the full and of the slower speed. Its distance grows
with the pair because the step is multiplied once more for each pair. The entry of a
table is compared with the exact cosine and sine of the angle that was computed, not of
that exact angle. For pair 17 of the pinned model at position 32767, an angle of 835
radians, the stated distance of the angle is 0.003 radian.

These distances are checked on the values of the oracle. They are not proved for every
input. The oracle compares 47 logarithms and 77 sines and cosines one by one, one value
in 16 of its sweeps of 130,584 and 116,558 words, and every plan, angle, entry and
rotated value of its 38 tables and 16 rotations.

Among the 77 angles are the eight 32-bit floats closest to a whole number of quarter
turns, where the least is left after the quarter turns are taken away. The closest is
`6f79be45`, about 7.73e28: it is 1.6e-9 away from one, its cosine is -1.6e-9 and its
sine is 1. With them are two of the largest floats. Taking the quarter turns away in
64-bit floats gives another cosine for nine of these ten angles.

Where the definitions fix a result exactly, the oracle requires that value and no
distance is allowed:

- the logarithm of 1 is a positive zero; that of a zero is minus infinity;
- the sine of a zero is that same zero, and its cosine is 1; no other sine or cosine is
  a zero, and none is outside -1 to 1;
- without extension, or with a factor of 1, the slower speed and the magnitude are 1;
- the slower speed is the float nearest to 1 / factor, and the two pairs where the speed
  changes are the whole numbers that exact arithmetic gives;
- every angle and every entry of a table is the word that the same operations give on
  fractions, each rounded on whole numbers; so is every rotated value, the sign of a
  zero included;
- at position 0 every pair holds the magnitude and a positive zero;
- a table of `1, 0` gives the values back, except that a negative zero can come back
  positive; a table of `0, 1` is a quarter turn: 3 and -4 become 4 and 3;
- every value of an embedding row is the scale of its block or its opposite.

On the values that it compares, the oracle requires more than a distance: the word.

- Each logarithm, sine and cosine must be the 32-bit float nearest to the exact value.
  So must the sine and the cosine of every angle of every table.
- The step between pairs must be the float nearest to the exact power. For a base one
  word over 1 and a head of 8 that float is 1 itself: the plan is accepted, and every
  pair then has the angle of the position.
- The magnitude must be the word that its three steps give on fractions.

A second writing that is one word off on any of these is stopped before the fixture is
written. Three logarithms of the fixture are not the nearest float: for `3c413d3a`,
`41178feb` and `6f31a8ec` the exact value is within a billionth of a step of the middle
of two floats, and the sum in 64 bits falls on the other side, at most 0.5000000009
step away. The oracle lists the three with their words and requires those; it refuses
a listed value whose word would be the nearest float after all. That the nearest float
comes for every other compared value is a fact about those values. It is not stated
for every float: what is stated for every float is the table above.

Outside the range of the last column, the result is still the same on every machine.
Where the slower speed or the slower angle is under 2^-126, it is a subnormal float
that has lost digits, and no distance is stated for the angle. A factor over 2^126
gives such a speed; the fixture holds the tables of the largest factor that is accepted.

## What is refused

A plan, in this order:

| Error | Cause |
|---|---|
| `InvalidShape` | a head of zero values, or of an odd number |
| `InvalidFrequency` | a base that is not a number over 1 |
| `InvalidScale` | a factor that is not a number of 1 or more, or that is one of the three largest floats: `1 / (1 / factor)` is then infinite and the magnitude would not be a number |
| `InvalidShape` | a trained context of zero |

`write_table` refuses a table whose length is not that of a head, with `InvalidLength`
and without writing.

A rotation, before anything is written and with the values left as they were, also when
the bad value comes after valid ones:

| Error | Cause |
|---|---|
| `InvalidLength` | no value, an empty table, a table of an odd length, values that are not whole rows of the table |
| `InvalidScale` | an entry of the table that is infinite or NaN |
| `NonFiniteInput` | a value that is infinite or NaN |

They are looked for in that order. Once the rotation has started, a result that is
infinite or NaN gives `NonFiniteOutput`: the values may be partly overwritten and are
to be discarded.

An embedding lookup, before anything is written:

| Error | Cause |
|---|---|
| `InvalidLength` | no token, or an output that is not one row per token |
| `RowOutOfRange` | a token that is not a row of the table, also after valid ones |

A scale that is infinite or NaN is refused earlier, when the table is
[opened](FORMAT.md): the rows of a lookup are always finite numbers.

## How it is checked

- Scenarios P01 to P07 of [positions.feature](../features/positions.feature), in
  [tests/positions.rs](../crates/tacosgpu-core/tests/positions.rs): every word of the
  [fixture](../fixtures/positions/README.md), the three kinds of pairs of the pinned model, every refusal.
- The Python oracle writes all of it a second time from this page, with no Rust code,
  and checks each result against exact arithmetic: π to 160 digits from a formula on
  whole numbers, sums of fractions for the sine and the cosine, and its own rounding to
  32 bits.
- [Its test](../scripts/tests/test_position_oracle.py) gives it wrong values that it must refuse:
  a result moved by one word, the other float around an exact value, a zero of the wrong
  sign, a missing result, a table written for another position, a table that follows a
  sine one word off. It also searches the floats closest to a quarter turn
  again, and computes the digits of 2/π again.
- Some values are in the fixture because one choice of the definitions decides their
  words, and a sweep would miss them. Two logarithms change if the sum stops at s¹¹/11.
  Two others are the only floats that change if ln 2 is held in one constant, and with
  a third the only ones that change if the sum is added to `e * LN2_HIGH` before
  `e * LN2_LOW`. These three are the logarithms that are not the nearest float: that
  other order of the additions gives the nearest float for the three, and the single
  constant for the first two. Two angles change if the sum of the sine stops at
  r¹³/13!, and one is the only positive float that changes if the sum of the cosine
  stops at r¹⁴/14!. The test of the oracle computes each of these other ways and
  requires other words.

```sh
python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv
python3 scripts/tests/test_position_oracle.py
cargo test --locked --offline -p tacosgpu-core --test positions
```

## Limits

- No model file is read here, and no value of the reference runtime is compared. Whether
  these functions, put together, give the logits of the pinned model is the subject of
  TG-006, with its own thresholds.
- The reference runtime takes its logarithm, power, sine and cosine from the C library
  of the platform. A step, an angle or an entry can differ from the runtime's in its
  last digits.
- A position is rounded to a 32-bit float first, as the runtime does: past 16,777,216,
  neighbouring positions share a table. The pinned model stops at 32768.
- A caller that keeps the tables of every position of a context of 32768 holds
  32768 × 128 values: 16 MiB. Nothing here decides that; the tables can also be written
  when needed.
- The sine and the cosine each run their two sums, and the quarter turns are counted on
  whole numbers of 128 digits. That is slow, on purpose simple, and not measured.
- With an extension and a base so close to 1 that the pairs where the speed changes are
  counted in millions, the oracle refuses the plan: computed in `f32` as above, a pair
  differs by a few units from the whole number that exact arithmetic gives, which the
  oracle requires. That was seen for bases up to 1.0000076. In every plan where it was
  seen the pair that differs is past the last pair of the head or under 0, where its
  value changes no table. No plan of the fixture is one of them: with an extension its
  bases are 2 and more.
- Some choices are margins that no test can see. A complete pass over the positive
  32-bit floats, made once and written in the
  [validation record](../icm/runs/s2-embedding-rope/03-validation.md), found no result that changes
  without the last four terms of the logarithm's sum, without the last two terms of
  the sine's sum or of the cosine's, or without the fourth word of 2/π. The same pass
  found no sine or cosine that is a zero or outside -1 to 1.
