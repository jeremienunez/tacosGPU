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
- The Python oracle, five files that share no code with the crate:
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

## Known limitations

No model file is read and nothing is compared with the reference runtime on the real
model: that is TG-006. The reference runtime's vector approximations of the exponential
are not reproduced. The stated distances are checked on the oracle's values, not proved
for every input. Nothing here is fast or measured: the square root works bit by bit and
the exponential divides 13 times. Embedding lookup, rotary positions and attention are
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
