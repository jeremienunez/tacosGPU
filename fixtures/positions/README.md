# Expected results of the embedding lookup and the rotary positions

[rotary_positions.tsv](rotary_positions.tsv) holds what the logarithm, the sine, the cosine, the
tables of positions, the rotation and the embedding lookup must give on fixed values.
The [positions page](../../docs/POSITIONS.md) defines them. The file is written by a Python
[oracle](../../scripts/position_oracle.py) that shares no code with the Rust crate, and the Rust
tests P01 to P06 must find every word of it.

```sh
python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv
python3 scripts/position_oracle.py --write fixtures/positions/rotary_positions.tsv
```

`--check` computes the lines again and refuses a file that differs. The two options
cannot be combined. Do not edit the file by hand.

## Values

Values, drawn rows and fingerprints are written as in the
[fixture of the row operators](../operators/README.md): a value is the 32-bit word of a float,
`draw:<count>:<seed>:<low>:<high>` is a row of drawn values, and
`fnv:<16 hexadecimal digits>` is the fingerprint of a result. Here a result of more than
16 values is always written as its fingerprint.

A plan is written in three fields: the number of values of a head, the word of the
frequency base, and `none` or `yarn:<word of the factor>:<trained context>`.

A 1-bit table is written in one of two ways:

- `hex:` and its bytes;
- `bytes:<count>:<seed>`: `count` drawn bytes. The 32-bit state starts at the seed. For
  each byte: `state ^= state << 13`, `state ^= state >> 17`, `state ^= state << 5`, on
  32 bits; the byte is `(state >> 8) & 255`. The second byte of each block of 18 then
  loses its bit 6, so that no scale is infinite or NaN. The first four bytes of
  `bytes:1728:3c6ef372` are `8c`, `2a`, `b3` and `70`; its twentieth is `06`.

## Lines

Fields are separated by tabs. A line that starts with `#` is a comment.

| Line | Fields |
|---|---|
| `ln` | value, expected logarithm |
| `ln_sweep` | first word, last word, step, count, fingerprint of the logarithms of every word from the first to the last by that step |
| `sin`, `cos` | angle, expected sine or cosine |
| `sin_sweep`, `cos_sweep` | the same fields as `ln_sweep` |
| `table` | name, plan, position, expected table: a cosine and a sine for each pair |
| `pairs` | name, plan, position, numbers of pairs, the cosine and the sine of each of these pairs |
| `rotate` | name, plan, position, values, expected values once turned by the table of that position |
| `rotate_with` | name, table, values, expected values |
| `embedding` | name, rows, values per row, table, tokens, expected rows one after the other |

The file holds 268 lines of results: 47 `ln`, 1 `ln_sweep`, 77 `sin`, 3 `sin_sweep`,
77 `cos`, 3 `cos_sweep`, 38 `table`, 2 `pairs`, 6 `rotate`, 10 `rotate_with` and
4 `embedding`. The sweeps hold 130,584 words for the logarithm and 116,558 for the sine
and for the cosine.

The head of 128 values, the base of 1,000,000 (`49742400`) and the extension by 4 from
a context of 8192 are those of the pinned model; 2048 and 1024 values are its 16 heads
of queries and its 8 heads of keys.

Some lines are there for one reason:

- the angles `6f79be45`, `50a3e87f`, `6ff9be45`, `5123e87f`, `437ce5f1`, `7079be45`,
  `6a1976f1` and `53b146a6` are the eight 32-bit floats closest to a whole number of
  quarter turns; `7ebdcda0` and `7f3dcda0` are two of the largest floats, also close
  to one;
- the two `pairs` lines write out, for positions 1 and 32767 of the pinned model, the
  first pair, the two pairs around each of the pairs 17 and 34 where the speed changes,
  and the last pair;
- the plan `largest_factor` has the largest factor that is accepted, `7f7ffffc`; the
  three floats after it are refused;
- the last five `ln` values, and the last three angles, are there because one choice of
  the [definitions](../../docs/POSITIONS.md) decides their words: a sum of the logarithm carried
  past s¹¹/11 for `3fa01be1` and `3f3506e2`; ln 2 in two constants for `3c413d3a` and
  `41178feb`; the lower part of `e` ln 2 added to the sum first for `6f31a8ec`; a sum of
  the sine carried past r¹³/13! for `401f2100` and `43e423f5`; a sum of the cosine
  carried past r¹⁴/14! for `4ecd11c7`;
- the plans `context_of_1`, `change_past_the_last_pair` and `change_past_every_pair`
  have the pairs where the speed changes before the first pair or past the last one;
- the plan `second_pair_held_at_head_minus_1` has its second pair held at 7, the bound
  of the reference runtime for a head of 8 values, where it would be 22;
- the plan `one_pair_largest_base` has a step between pairs that is a subnormal float;
- the plan `magnitude_in_three_steps` has a factor of 12, for which the magnitude
  `w * (1 / w) * w` is `3f9fce8a`, one word under `w`;
- position 16777217 of the pinned model is not a 32-bit float: its table is that of
  position 16777216;
- `no_turn_signed_zeros` records that a negative zero can come back positive, and
  `products_under_the_smallest_normal` what products under 2^-126 give.

## What the oracle checks before writing

Each logarithm, sine and cosine is compared with exact arithmetic, and the oracle stops
if one is not the 32-bit float nearest to the exact value; for the sweeps, one value in
16 is compared, and none may give a NaN. Three logarithms are the other float around
the exact value, half a step and less than a billionth of a step away: `3c413d3a`,
`41178feb` and `6f31a8ec` are listed in the oracle with their words, and those words
are required. In each plan the step must be the float nearest to the exact power, the
slower speed the float nearest to the exact inverse of the factor, the two pairs the
exact ones, and the magnitude the word that its three steps give on fractions. Every
angle, every entry of a table and every rotated value must be the word that the same
operations give on fractions, each rounded on whole numbers by the oracle's own
rounding; the sine and the cosine of each angle must be the nearest floats too. Every value of an embedding row must be the scale
of its block or its opposite. The oracle also stops on a zero of the wrong sign, on a
missing result, and where the positions page fixes a value exactly and another one
comes. It prints the largest distances it measured; its
[test](../../scripts/tests/test_position_oracle.py) pins that line and tries the oracle on wrong
values that it must refuse.
