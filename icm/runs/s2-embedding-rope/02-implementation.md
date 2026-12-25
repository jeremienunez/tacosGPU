# TG-004 implementation — the embedding lookup and the rotary positions

Branch `feature/tg-004-embedding-rope`, cut from `main` at `f041b0b`.

## Changed

- [elementary/](../../../crates/tacosgpu-core/src/elementary/): `ln_f32`, `sin_f32` and `cos_f32`, in three
  new files. The exponential is split in two so that the step between pairs can be a
  power computed in 64 bits and rounded once; `exp_f32` gives the words it gave.
- [positions/](../../../crates/tacosgpu-core/src/positions/), a new folder of three files:
  `RotaryPositions`, the plan of a model, with `RotaryScaling` for its extension;
  `write_table`, the cosines and sines of one position.
- [operators/](../../../crates/tacosgpu-core/src/operators/): `rope_f32` and `embedding_f32`, one file each.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) exports them and gains one error,
  `InvalidFrequency`. No dependency, no `unsafe`, no allocation; the core stays `no_std`.
- [tests/positions.rs](../../../crates/tacosgpu-core/tests/positions.rs): seven tests for
  [P01 to P07](../../../features/positions.feature), and two on the fixture itself. The reader of the
  fixture is [position_fixture.rs](../../../crates/tacosgpu-core/tests/support/position_fixture.rs).
- The Python oracle, seven files that share no code with the crate:
  [position_elementary.py](../../../scripts/position_elementary.py) (logarithm, sine, cosine a second
  time), [position_mirror.py](../../../scripts/position_mirror.py) (plan, table, rotation, lookup a
  second time), [position_fractions.py](../../../scripts/position_fractions.py) (π, exact sine,
  cosine, logarithm and power, rounding to 32 bits on whole numbers),
  [position_exact.py](../../../scripts/position_exact.py) and
  [position_exact_rotary.py](../../../scripts/position_exact_rotary.py) (the comparisons),
  [position_cases.py](../../../scripts/position_cases.py) (the values) and
  [position_oracle.py](../../../scripts/position_oracle.py) (`--write` or `--check`). They reuse the
  32-bit arithmetic and the fixture helpers of the first slice's oracle.
  [Its test](../../../scripts/tests/test_position_oracle.py) tries each part on wrong values.
- [operator_mirror.py](../../../scripts/operator_mirror.py): the exponential of the first oracle is
  split the same way. Its fixture of 137 lines is reproduced unchanged.
- [The fixture](../../../fixtures/positions/rotary_positions.tsv) and [its page](../../../fixtures/positions/README.md).
- [ci.yml](../../../.github/workflows/ci.yml): two steps in the `test` job, on both Linux
  runners. The oracle must reproduce the committed fixture, then its test runs.
- [Positions page](../../../docs/POSITIONS.md): definitions, distances, refusals, limits.

## Design

- **Read before coding.** The definitions come from the scalar code of llama.cpp at
  `868803eb50d0c014f8c68a6ab94a877e90920416`, as the [scope](01-scope.md) lists file by file,
  and from the metadata of the pinned model: head 128, base 1,000,000, YaRN by 4 from
  a trained context of 8192.
- **A plan, then a table per position.** `RotaryPositions::new` computes once what the
  model fixes: the step between pairs, the slower speed, the two pairs between which
  the speed changes, the magnitude. `write_table` fills a row that the caller owns. The
  rotation is then an operator on rows, like the four of the first slice.
- **The angle is carried from pair to pair**, multiplied by the step each time, as the
  reference does. It is not computed anew for each pair: the words would differ.
- **Quarter turns on whole numbers.** The size of the angle, a whole number of 24
  digits times a power of 2, is multiplied by 128 digits of 2/π taken from a constant
  of 256. The product modulo 2^128 is the angle in quarter turns modulo 4, with 126
  digits after the point. Its two upper digits, after half a quarter turn is added, are
  the nearest whole number of quarter turns; the rest is the part of a turn that the
  two sums receive. No float is involved before that part: the largest float is reduced
  as exactly as 1.
- **Logarithm, sine and cosine in 64 bits, rounded once.** Sums of 13, 10 and 11 terms.
- **Order of the refusals.** A plan: the head, the base, the factor, the trained
  context. A rotation: the lengths, the table, the values; these leave the values as
  they were. A lookup: the lengths, then the tokens, before anything is written.
- **The fixture records words**, as in the first slice, with the same drawn rows and
  fingerprints. A wide 1-bit table is drawn byte by byte with the same small generator;
  the second byte of each block loses a bit so that no scale is infinite or NaN.
- **The oracle checks exactly.** The plan, every angle, every entry of a table and
  every rotated value must be the word that the same operations give on fractions,
  each rounded to 32 bits on whole numbers by a rounding of the oracle's own. The
  elementary functions are compared with exact values: π from a formula on whole
  numbers, sums of fractions with a precision that grows with the angle. The distances
  of the positions page are then measured on top.

## Found while writing the records

Three things were found by reading the code again against its page, after the seven
scenarios passed. Each was corrected with its test first.

1. **The three largest factors gave a plan whose magnitude was not a number.** The
   slower speed is `1 / factor`, and the magnitude needs `1 / speed`. For the factors
   `7f7ffffd`, `7f7ffffe` and `7f7fffff`, the speed is rounded to 2^-128 and its inverse
   is infinite; the magnitude was then infinity times zero. `RotaryPositions::new`
   returned that plan without an error, and its tables held only NaN. The test of P07
   was written first and failed (`Ok` where `InvalidScale` is expected, and
   `InvalidShape` named before it with a context of zero); the plan now refuses a
   factor whose `1 / (1 / factor)` is infinite, in Rust and in the Python mirror. The
   largest factor that is accepted, `7f7ffffc`, has a plan in the fixture, and P07
   requires its tables to hold finite numbers.
2. **The distance of the angle was stated wherever the oracle looked.** With that
   largest factor the slower speed is a subnormal float and has lost digits. The page
   now states the distance where neither the slower speed nor the slower angle is
   under 2^-126, and the check measures it there only; every word is still required
   everywhere.
3. **No value told the magnitude in three steps from the magnitude in one.** For the
   factors 2, 3 and 4, and for the largest, `w * (1 / w) * w` is `w` itself. A plan
   with a factor of 12 was added: there the result is `3f9fce8a`, one word under `w`.

Five assertions written during the work were wrong, and were corrected before any
commit: two counts in the Rust tests, the smallest 16-bit scale in the test of the
oracle, a claim that taking the quarter turns away in 64-bit floats gives another word
for each of the ten hard angles (it does for nine; the tenth is a cosine of exactly
-1), and a float quoted as 3.09e29 in the page that is 7.73e28. No word of the fixture
was involved.

## Found by the deliberate faults

Faults were then put one at a time in a throwaway copy, as for the first slice; the
[validation record](03-validation.md) lists them. A first run of 98 faults left 15
uncaught, and they were of four kinds.

1. **A case did not show what its comment said.** `change_past_the_last_pair` was meant
   to show the bound of the second pair where the speed changes, `head - 1`. Its head
   has 8 values, so pairs 0 to 3 only: both pairs, 5 and 7, are past them, and the
   bound changes nothing. The comment is corrected. A plan was added,
   `second_pair_held_at_head_minus_1`: with a base of 2 and a trained context of 256,
   the second pair is 22 before it is held at 7, and holding it at 7, at 8, at 3 or
   not at all gives four different tables.
2. **Choices that no value pinned.** A complete pass over the 2,139,095,039 positive
   32-bit floats, made once with a throwaway program, compared each function with the
   same function written otherwise. Where a result changes, values were added to the
   fixture: two logarithms that need the sum carried past s¹¹/11 (2,408 floats do);
   the two floats whose logarithm needs ln 2 in two constants, and the third that
   needs the lower part of `e` ln 2 added first; two of the 22 floats whose sine needs
   the sum carried past r¹³/13!; the one float that needs the sum of the cosine carried
   past r¹⁴/14!. The test of the oracle computes each the other way and requires
   another word.
3. **Margins.** The same pass found no float whose word changes without the last four
   terms of the logarithm's sum, without the last two terms of the sine's or of the
   cosine's, without the fourth word of 2/π, or when the quarter turns are taken away
   from 1 on instead of 0.5. These are kept as they are: the simpler forms would give
   the same words, and the decision is left to the owner.
4. **Faults that were not faults.** Two faults of the list rounded a value to 32 bits a
   second time, which changes nothing by construction: they were removed from the
   list. One changes no result for a reason of its own: cutting the first pair towards
   zero instead of down differs only for a pair under zero, which is brought to 0
   either way.

A plan with one pair and the largest base was added too: its step between pairs is a
subnormal float, and the stated distance of the step is measured there.

## Found by faults in the second writing

The faults above are in the Rust code, and the fixture judges them. A last series was
put in the second writing itself, in Python, in a throwaway copy, and the fixture was
written again each time: would the oracle's own checks stop a second writing that goes
wrong? The first review of the first slice had found six such faults accepted.

Of 71 faults, the checks as they were stopped 59, and 4 changed no line. **8 were
written without a word**, each with other lines than the committed fixture:

| Fault in the second writing | Lines that changed |
|---|---|
| sum of the logarithm stopped at s¹¹/11 | 4 logarithms |
| lower part of ln 2 dropped | 2 logarithms and the sweep |
| ln 2 in one constant | 2 logarithms |
| π/2 as a 32-bit float where the part of a turn is multiplied | 12 sines, 8 cosines, the six sweeps, 26 tables, both lines of pairs, 4 rotations |
| sum of the sine stopped at r⁹/9! | 2 sines, the six sweeps, 1 table, 1 rotation |
| sum of the sine stopped at r¹³/13! | 2 sines |
| sum of the cosine stopped at r¹⁴/14! | 1 sine |
| magnitude reached in one step | 2 tables |

None leaves what the page states: each result is still one of the two floats around
the exact value, or within the four steps of the magnitude. `--check` refuses such a
file against the committed one, and the Rust tests fail on it. But the oracle alone,
asked to write, wrote it.

The tests came first: 17 values one word off were given to the checks, and 13 were
accepted; the test of the oracle stopped on the first. The checks now require the word
on every value that they compare:

- a logarithm, a sine, a cosine and the step between pairs must be the 32-bit float
  nearest to the exact value;
- the magnitude must be the word that its three steps give on fractions, with a
  logarithm that goes through its own check;
- the sine and the cosine of every angle of every table go through their checks too.

Requiring the nearest float showed something that the distances had hidden. **Three
logarithms of the fixture are not the nearest float**: for `3c413d3a`, `41178feb` and
`6f31a8ec` the exact value is within a billionth of a step of the middle of two floats,
and the sum in 64 bits falls on the other side, 0.5000000006, 0.5000000003 and
0.5000000009 step away. They are the three values that the complete pass had found for
another reason. The oracle lists them with their words, requires those words, and
refuses a listed value whose word is the nearest float after all. Every other compared
value has the nearest float: 36 logarithms, 72 sines and 72 cosines taken one by one
(the other single values are zeros, infinities, NaN, negative values and 1, whose
results are fixed exactly); one swept value in 16, which is 8,162 logarithms, 7,285
sines and as many cosines; the sine and the cosine of the 834 angles of the tables that
are not zero; the logarithm in each magnitude; the step of every plan.

The same 71 faults again: 67 are stopped, 4 change no line, none is written with other
lines. The 4 are margins that the complete pass names: a sum of 12 terms for the
logarithm, of 9 for the sine, of 10 for the cosine, and the fourth word of 2/π. The
fixture did not change: its 268 lines are found again, with the same largest distances.

Three faults of the first list changed nothing by construction and were written again:
they moved a result to the next 64-bit float, which is rounded back to the same 32-bit
word. A fourth, a speed of 1 left out without extension, multiplies by 1 and was
removed from the list.

## Deviations from the scope

- **The sweeps are half as dense.** 130,584 words for the logarithm and 116,558 for the
  sine and for the cosine, where the scope says 261,152 and 232,934: the oracle then
  runs in under 20 seconds, where it took 35. The single values are the ones of the
  scope.
- **The fixture holds 268 lines, not 250**: 47 logarithms, not 42; 77 angles, not 74;
  38 tables over 16 plans, not 31 over 11. The plans are those of the section above
  and of the next one, and the single values are those that the deliberate faults
  asked for. Of the 250 lines first computed, only the seven lines of sweeps changed.
- **One refusal more** than the scope lists: the three largest factors.
- **The oracle requires more than the scope's distances**: the word, as the section
  above says. The stated distances are unchanged, and are still measured.
- **P03 and P07 say more** than the scope's rows: a position is rounded to a 32-bit float
  first (the table of 16,777,217 is that of 16,777,216); the largest factor that is
  accepted gives finite tables; a table of an odd length is refused even when the
  values are whole rows of it.

## Review of pull request 16

The owner reviewed the slice at `ca12db9` and asked for two corrections before merging,
both P3. They are on `correction/tg-004-embedding-rope/pr-16`, cut from the feature at
that commit, proposed as [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17).

- **The oracle refused a right step.** The exact check of the plan required a step
  between pairs strictly under 1. For a base one word over 1 and a head of 8 the exact
  power is 0.49999996 step under 1, the float nearest to it is 1, and the second
  writing gives 1: the check stopped on "plan: step 1.0 is 0.49999996274710035 steps
  away". The range is now `0 < step <= 1`, as the review gives it. The comparison of
  words that follows is unchanged: for that plan the float under 1 and the float over
  1 are still refused. One line of [position_exact_rotary.py](../../../scripts/position_exact_rotary.py).
- **A result out of range was tried in the first value of a pair only.** P07 and the
  test of the second writing had one case, where `x0 cos - x1 sin` leaves the 32-bit
  range and `x0 sin + x1 cos` is 0. With the control of the second result removed,
  every test passed, in the Rust code and in the second writing. The case of the
  review is added to both tests: two values of the largest float and a table of
  `1, 1`, where the first result is 0 and the second leaves the range.

Three additions of the same kind, each in a commit of its own:

- **The result out of range, late.** Both cases above are in a single row, and a
  control that looked at the first row only passed every test in both writings. One
  case more in both tests: the second result alone, after results that fit, in the
  last pair of the second row.
- **The plan of the review, in the Rust tests.** No test of the Rust code built a plan
  whose step is exactly 1: a step that came out as the float under 1 for that plan
  passed every test. P03 now writes its table. At position 1 every pair is the cosine
  and the sine of 1, `3f0a5140` and `3f576aa4`; at position 32767 every pair is the
  first one. The test of the second writing requires the same words from its own
  table, so the two writings are compared on this plan without a new line in the
  fixture.
- **The exact checks themselves.** Three parts of their compound requirements could be
  removed without a failing test: that a rotated result is finite, which alone refuses
  a result out of range, since exact arithmetic gives that same infinity; that the
  entries of a table are within their stated distance; that its angles are within
  their stated allowance. Each now has its test.

The source of the crate and the fixture, 268 lines, are unchanged.

**Found and left as it is.** With an extension and a base within 64 words of 1, the
exact check still refuses the plan of the second writing, for another reason. The
pairs where the speed changes are counted in millions there. Computed in `f32` as the
[positions page](../../../docs/POSITIONS.md) defines them, they differ by a few units from the whole
numbers of exact arithmetic, which the check requires. In every plan where this was
seen, the pair that differs is past the last pair of the head or under 0, where its
value changes no table. So the plan of the review is accepted without an extension and
refused with one. What the check should require of such pairs is a choice, left to the
owner; the page states it in its limits. Figures in the
[validation record](03-validation.md), section "Review of pull request 16".

## Commands

```sh
python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv
python3 scripts/tests/test_position_oracle.py
cargo test --locked --offline -p tacosgpu-core --test positions
```
