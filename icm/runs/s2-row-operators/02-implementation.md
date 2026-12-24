# TG-004 implementation — the row operators

Branch `feature/tg-004-row-operators`, cut from `main` at `6eb91b7`.

## Changed

- [elementary/](../../../crates/tacosgpu-core/src/elementary/): `sqrt_f32` and `exp_f32`, the
  two functions that Rust does not have without the standard library.
- [operators/](../../../crates/tacosgpu-core/src/operators/): `rms_norm_f32`, `swiglu_f32`,
  `softmax_f32` and `add_f32`, one file each. All six are exported from
  [lib.rs](../../../crates/tacosgpu-core/src/lib.rs), which gains one error,
  `InvalidEpsilon`. No dependency, no `unsafe`, no allocation; the core stays `no_std`.
- [tests/operators.rs](../../../crates/tacosgpu-core/tests/operators.rs): seven tests for
  [O01 to O07](../../../features/operators.feature), and two on the fixture itself. The
  reader of the fixture is in
  [operator_fixture.rs](../../../crates/tacosgpu-core/tests/support/operator_fixture.rs).
- The Python oracle, five files that share no code with the crate (six since the
  review follow-up below, with `operator_fractions.py`):
  [operator_float32.py](../../../scripts/operator_float32.py) (32-bit arithmetic),
  [operator_mirror.py](../../../scripts/operator_mirror.py) (the operators a second time),
  [operator_exact.py](../../../scripts/operator_exact.py) (the comparison with exact
  arithmetic), [operator_cases.py](../../../scripts/operator_cases.py) (the values) and
  [operator_oracle.py](../../../scripts/operator_oracle.py) (`--write` or `--check`).
  [Its test](../../../scripts/tests/test_operator_oracle.py) tries each part on wrong values.
- [The fixture](../../../fixtures/operators/row_operators.tsv) and [its page](../../../fixtures/operators/README.md).
- [ci.yml](../../../.github/workflows/ci.yml): two steps in the `test` job, on both Linux
  runners. The oracle must reproduce the committed fixture, then its test runs.
- [Operators page](../../../docs/OPERATORS.md): definitions, distances, refusals, limits.

## Design

- **Read before coding.** The definitions come from the scalar code of llama.cpp at
  `868803eb50d0c014f8c68a6ab94a877e90920416`: `ggml-cpu/ops.cpp`, `vec.h` and `vec.cpp`
  for the four operators, `src/models/qwen3.cpp` and `src/llama-graph.cpp` for where the
  pinned model calls them.
- **Square root on whole numbers.** The digits of the value are shifted to a number of
  49 or 50 bits; its whole root, of 25 bits, is found bit by bit, and the last bit
  rounds the 24 others. An odd root of 25 bits is never the exact root, so no tie
  exists and no carry reaches the exponent: the first writing had a branch for each,
  both unreachable, and they were removed.
- **Exponential in 64 bits, rounded once.** `x = k ln 2 + r`, a sum of 14 terms in `r`,
  an exact product by `2^k`, and one rounding to 32 bits.
- **Order of the refusals**: lengths, epsilon, gain, values. These four leave the
  values as they were. A result that is not finite is found while computing, and the
  values may then be partly overwritten.
- **A level that is zero or infinite is refused.** Found in review before the commit:
  a mean square plus epsilon over the 32-bit range gave a scale of zero, and the
  operator returned a row of zeros without an error. It is `NonFiniteOutput` now, in
  Rust and in the Python mirror, with a case on both sides.
- **The fixture records words.** A row is written as its 32-bit words, or as
  `draw:<count>:<seed>:<low>:<high>` for the wide ones, which the Rust tests draw again
  with the same small generator. A result is its words, or a 64-bit fingerprint over
  them. Each test counts what it compared.
- **The oracle is checked too.** Before writing a word it compares it with exact
  arithmetic on fractions and stops beyond the stated distance. It reads the recorded
  file with a bound before computing, and `--check` and `--write` cannot be combined.

## Deviations from the scope

- **The fixture holds 135 lines, not 123.** Deliberate faults, put one at a time in the
  code, showed three ways of computing otherwise that no value of the first fixture
  could see: `k` cut instead of rounded in the exponential, squares kept in 64 bits in
  the normalization, and epsilon added to a mean still in 64 bits. Twelve lines were
  added in two commits, `5594534` and `2d46548`: nine exponentials (59 instead of 50)
  and three cases of normalization (14 instead of 11). No word of the first 123 lines
  changed. The validation record lists the faults.
- **O03 says one thing more** than the scope's row: the squares, then their mean, are
  rounded to 32 bits. The Rust test computes both other ways and requires other words.

## Review follow-up

The owner's review of [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14) at `127f3fd`, given on 2026-12-24,
asked for three corrections before merging. They are made on
`correction/tg-004-row-operators/pr-14`, cut from the feature at `127f3fd` and proposed
as [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15).

1. **P2, digits lost in an intermediate value** (`f0b811b`). The normalization computes
   `x * scale`, rounds it to 32 bits, then multiplies by the gain. The gated activation
   does the same with `gate / (1 + exp(-gate))` and the other value. Under the smallest
   normal float, about 1.2e-38, that rounding is to a multiple of 2^-149, and the gain
   then multiplies what was lost. With the smallest float as value, the largest as gain
   and an epsilon of 4, the result is 0 where the exact one is 2.38418565e-7: 16,777,215
   steps. The [operators page](../../../docs/OPERATORS.md) stated 6 and 5 steps wherever the
   result is not subnormal. That was wrong for this case: the result is not subnormal,
   the intermediate value is. The oracle held no such case, so it said nothing.
   - The page now states the steps where the intermediate value is at least 2^-125 in
     size. Under it: the stated steps plus 2^-150 times the size of the gain, or of the
     other value.
   - [operator_exact.py](../../../scripts/operator_exact.py) checks exactly that on every value, and counts a
     subnormal result in the steps of the subnormal floats instead of skipping it.
   - The two cases of the review are in the fixture, each with a second value, 3 × 2^-149,
     whose intermediate value is rounded up. O03 and O04 assert the zero and the
     16,777,215 steps.
   - The operators compute as before, and no word already recorded changes. The order
     of the operations is the one of the scalar code of the reference runtime, which
     this slice follows operation for operation. Computing in another order would give
     other words than that code: it is a decision for the owner, not taken here.
2. **P2, wrong values accepted by the exact checks** (`3de6848`). The comparison with
   the committed fixture caught each of them, but `--write` would have recorded them.
   - `check_sqrt`: the root of a positive value must be positive; a zero and infinity
     come back with the same word; a NaN is right only for a NaN or a negative value.
   - `single_lines`: every value goes through its check, which knows the values that
     have no result. Before, a NaN result or an infinite value skipped the check. A
     sweep now refuses a NaN on every value, not on one in sixteen.
   - `check_rms_norm` and `check_swiglu`: the sign of every result, and a zero where
     the exact result is zero, are checked first, before any range is looked at.
   - `check_softmax`: as many probabilities as scores, each finite, between 0 and 1 and
     not a negative zero, and their exact sum within 2^-22 of 1.
   - `check_add`: when the exact sum is halfway between two floats, the result must be
     the one whose word is even.
3. **P3, a NaN in a later row** (`6ba2a6f`). O07 gives the normalization two rows, the
   first valid and the second with a NaN, then with each infinity: `NonFiniteInput`, and
   the four values keep their words. The operator already looked at every value before
   writing any; the case was missing from the test.

Regression tests were written first, in `6ba2a6f`, pushed alone:

- [test_operator_oracle.py](../../../scripts/tests/test_operator_oracle.py): the two cases of the review, with the zero,
  the 16,777,215 steps, and a result that loses more than stated refused; then each of
  the six faults given to its check, with the right value beside it.
- [operators.rs](../../../crates/tacosgpu-core/tests/operators.rs): O03 and O04 read the two new cases from the fixture and
  measure the loss themselves; O07 has the two-row case; the fixture has 137 lines.
- [operators.feature](../../../features/operators.feature): one sentence more in O03, O04 and O07.

Beyond the review, of the same kind:

- O07 also gives the gated activation a bad value late in its other row, in `1aa7b65`:
  a deliberate fault showed that the earlier cases could not see that row checked while
  the first value was already written. The operator did not have the fault.

And in `3de6848`:

- the checks of the normalization, of the gated activation and of the addition count
  their results and refuse an infinite one, as the softmax's does;
- `check_add` requires the sign that IEEE 754 gives to a sum that is exactly zero;
- `check_exp` refuses a negative result and knows the values that the old filter kept
  away from it: NaN gives NaN, infinity gives infinity, minus infinity gives zero;
- the helpers on fractions moved to [operator_fractions.py](../../../scripts/operator_fractions.py), so that each code
  file stays within 200 lines.

The crate's source is untouched by the correction: `git diff 127f3fd f0b811b` is empty
under `crates/tacosgpu-core/src`. The core stays `no_std`, without allocation.

## Second review, on pull request 15

The owner's review of [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) at `f5a86fe`, given on 2026-12-24, found two
wrong results that the exact checks still accepted when the fixture is written again.
Both are results that the [operators page](../../../docs/OPERATORS.md) fixes exactly, and that the checks
compared within a distance. They are corrected on the same branch, as written.

1. **The exponential of zero** (`59fde40`). `check_exp` allowed under one step, and the
   float just under 1, `0.99999994`, is half a step from 1. The page and O02 say exactly
   1. The check now has `require(x != 0.0 or y == 1.0, "exp(0) must equal 1")`.
2. **A gate at -88.73 or under** (`59fde40`). Under -88 `check_swiglu` only required a
   result within 2^-120 times the other value: -1e-7 passed for a gate of -1e30 and a
   value of 1e30. There `exp_f32(-gate)` is infinite and the result is a zero, as the
   page and O04 say. The condition is now `zero = g == 0.0 or u == 0.0 or g <= -88.73`,
   and the zero must have the sign of the product.

Regression tests first, in `5daa974`, pushed alone: the float under 1 for both zeros,
through the check and through the lines of single values; six wrong results for gates
of -89, of the 32-bit float nearest to -88.73 and of -1e30, a zero of the wrong sign
among them, each beside the right result, which is accepted; and the last gate whose
`exp_f32(-gate)` is finite, `0xC2B17217`, about -88.72283, which keeps a result that is
not zero.

Of the same kind, looked for after that review by reading every result that the page
fixes exactly, in `318f536`, a commit of its own:

- past the ends of its range the exponential must be exactly zero or exactly infinity.
  The smallest float was accepted for -104.5 and -1000, and a finite result at 1e30
  ended in a Python error instead of a refusal;
- a probability must be exactly zero when its score is more than 104 under the
  largest, where the exponential is zero. The smallest float was accepted.

One assertion of `5daa974` was wrong and is corrected in `318f536`: it required a
distance of exactly 0 for the right result of a softmax, where the check returns a
share of the allowance. It now requires that the right result is accepted. No other
line of those tests changed.

The crate's source and the fixture are untouched by this second correction.

## Known limitations

No model file is read and nothing is compared with the reference runtime on the real
model: that is TG-006. The reference runtime's vector approximations of the exponential
are not reproduced. The stated distances are checked on the oracle's values, not proved
for every input. Nothing here is fast or measured: the square root works bit by bit and
the exponential divides 13 times. A product that falls under the smallest normal float
loses its digits before the gain multiplies it, as stated in the review follow-up.
Embedding lookup, rotary positions and attention are
the next slices of TG-004.

## Validation commands

```sh
python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv
python3 scripts/tests/test_operator_oracle.py
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo +1.81 test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
CARGO_TARGET_WASM32_WASIP1_RUNNER="node $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
```
