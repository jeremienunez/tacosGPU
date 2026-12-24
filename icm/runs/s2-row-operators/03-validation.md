# TG-004 validation — the row operators

Tested revision, 2026-12-24, branch `feature/tg-004-row-operators`: `d8043f6`, on
GitHub runners and on one local machine. `d8043f6` adds the implementation record to
`2d46548`; the code, the tests, the scripts and the fixture are the same in both.

## CI on native runners

`Core correctness` passed for `d8043f6` with rustc 1.100.1: [run 51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) on the
push and [run 51648290234](https://github.com/jeremienunez/tacosGPU/actions/runs/51648290234) on the pull request, six jobs each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the oracle reproduces the 135 lines of the fixture and its test passes; registry (39 mapped, 12 future, 51), layout (83 files), ICM; O01 to O07 and the two tests of the fixture pass, with the 30 older mapped tests; release build and both smoke runs |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The oracle, in Python on ARM64, writes the same 135 lines; the Rust tests find the same words |
| `wasm-test` | the nine tests of `tests/operators.rs` pass as `wasm32-wasip1` under Node.js, with the other core tests |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy 0.1.100 on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, O01 to O07 included |

The same file of expected words is found on x86-64, ARM64 and WASM32: that is the claim
of the [operators page](../../../docs/OPERATORS.md), and these runs are its evidence.

## Local environment

Linux 6.12 x86-64, Intel Xeon Platinum 8167M, commands pinned to 2 cores at low
priority. rustc and cargo 1.95.0, rustc 1.81.0 for the declared minimum version,
Python 3.9.25, Node.js 26.15.1 for the WASI runner. Offline, locked dependencies.

## Local results, on `2d46548`

| Command | Result |
|---|---|
| `python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv` | matches 135 lines. Largest distances: add 0.500, exp 0.500, rms_norm 2.397, softmax 0.708 of its allowance, sqrt 0.500, swiglu 2.210; 261,152 and 272,875 swept values |
| `python3 scripts/tests/test_operator_oracle.py` | passed |
| `python3 scripts/check_bdd.py` | 39 mapped Rust tests, 12 future scenarios, 51 total |
| `python3 scripts/check_oracle.py`, `check_icm.py`, `check_layout.py` | passed; 83 code files within 200 lines |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning |
| `cargo test --workspace --locked --offline` | 17 + 9 + 4 + 9 tests, 1 benchmark test and 1 doctest passed; 2 ignored (G01 and M08 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | the same core tests passed, O01 to O07 included |
| `cargo build --workspace --release --locked --offline` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |

The nine tests of `tests/operators.rs` are `bdd_o01_square_root`,
`bdd_o02_exponential`, `bdd_o03_rms_norm`, `bdd_o04_swiglu`, `bdd_o05_softmax`,
`bdd_o06_residual_add`, `bdd_o07_operator_refusals`, `fixture_has_only_known_lines`
and `drawn_rows_are_the_documented_ones`.

## Two writings, one result

The Python oracle and the Rust code were written apart from the definitions of the
operators page. The oracle wrote the fixture before any Rust code existed. The first run
of the Rust tests found every word, with no change on either side.

Before writing a word, the oracle compares it with exact arithmetic on fractions, and
stops beyond the stated distance: every single value, one value in 16 of the sweeps,
every value of the 35 cases of rows.

## Deliberate faults

57 faults were put one at a time in a throwaway copy of `2d46548`, and
`cargo test -p tacosgpu-core --test operators` was run on each. The script is not part
of CI. 45 faults are in the code and 12 in the fixture.

| Where | Faults | Caught by |
|---|---|---|
| square root: rounding, parity of the shift, subnormal exponent, negative value, first bit of the search | 5 | O01, and O03 for three of them |
| exponential: 6 terms, 11 terms, low part of ln 2 dropped, `k` cut, either threshold moved, sum rounded to 32 bits before the power | 7 | O02; O04 or O05 for four of them |
| normalization: epsilon dropped (2 ways), squares in 64 bits, sum in 32 bits, mean and epsilon added in 64 bits, gain before scale, division by the root, all values as one row | 8 | O03 |
| normalization: level, epsilon, gain or whole rows not checked, infinite level accepted | 5 | O07 |
| gated activation: sign of the exponent, `up` dropped, product before division, whole formula in 64 bits | 4 | O04 |
| gated activation: lengths, values or result not checked | 3 | O07 |
| softmax: largest score not subtracted, wrong largest, sum in 32 bits, division, product kept in 64 bits | 5 | O05 |
| softmax: scores not checked | 1 | O07 |
| addition: subtraction; update or result not checked | 3 | O06, O07 |
| every operator: NaN alone refused, infinities accepted | 1 | O07 |
| fixture: one word or one fingerprint altered in each kind of line, last line removed, all lines removed | 12 | the test of that kind; `fixture_has_only_known_lines` for the removals |

54 make at least one test fail. The 3 others, all in the exponential, change no result:

| Fault | Why no test can see it |
|---|---|
| sum one term shorter, 12 terms | 0 float of 2,240,020,482 has another result |
| ln 2 in one constant instead of two | 0 float of 2,240,020,482 has another result |
| another whole number taken for `k` when `x / ln 2` is near a half | of the 16,250,286 floats within 0.05 of a half, 0 has another result with the other `k`; no float falls exactly on a half |

These counts come from two throwaway programs, each run once on one core. The first, 15
minutes, compares the function of the core with the same function with one line
changed, word for word, on every 32-bit float from 0 to 89.5 and from -0 to -104.5:
past both ends of the range where the result is neither infinite nor zero. The second,
42 seconds, computes the floats near a half with both whole numbers.

## What the first round found

The first round had 42 faults and the fixture 123 lines. 39 were caught. Of the 3
others, one changes nothing (the sum one term shorter) and two were real:

- **`k` cut instead of rounded.** The complete pass finds 7 floats whose result changes,
  and 2 that change when the sum stops two terms earlier. The sweeps, one word in 8209,
  held none of them. The 9 values are in the fixture since `5594534`.
- **Squares kept in 64 bits in the normalization.** No row of the 11 first cases
  changed. Two cases were added: one of two values, one of 2048 where 1514 words change.

A second round of 9 faults found a third: **epsilon added to a mean still in 64 bits**.
One case of two values is in the fixture since `2d46548`. The last round, 57 faults on
135 lines, is the table above.

The test of the oracle and O03 compute these other ways and require other words, so
the added lines cannot lose their purpose unseen.

## Limits of this evidence

- The stated distances hold on the values of the oracle. They are not proved for every
  input, and the oracle checks one swept value in 16 against exact arithmetic.
- WASM32 is run under Node.js with WASI, not in a browser.
- No model file is read. That these operators, put together, give the logits of the
  pinned model is not shown here: it is the subject of TG-006.
- No speed is measured.
- The complete passes over the floats and the deliberate faults are one-time local runs.
  CI repeats neither; it holds the values and the cases they produced.
