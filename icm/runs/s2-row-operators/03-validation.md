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

## Review fixes, `6ba2a6f` to `f0b811b`

Correction of [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14), proposed as [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15). All runs
are of 2026-12-24. Local runs are on the owner's VM, Linux x86-64, Python 3.9.25, Rust
1.95.0 and 1.81.0.

**The points of the review, reproduced on the code as reviewed**, `127f3fd`:

| Point | Result before the corrections |
|---|---|
| normalization: value 2^-149, gain the largest float, epsilon 4 | 0.0, where the exact result is 2.3841856489e-07: 16,777,215 steps |
| gated activation: gate 2^-149, other value the largest float | 0.0, same exact result, same distance |
| the oracle | held no such case, so it said nothing. Given the two cases, its checks stop on them: the page stated 6 and 5 steps there, which the operators do not give |
| 16 wrong values given to the checks in place of the right ones: a negative root, a NaN for a root and for an exponential, 5 for the exponential of minus infinity, 5 and 1 where the exact result is zero or subnormal in both operators, a probability missing, negative, over 1 or NaN, four quarters each 1e-7 too high, a tie rounded to the odd float, +0 for (-0) + (-0), a sum missing | 15 accepted. The 16th, a NaN among probabilities, ended in a Python error, not in a refusal |
| normalization, two rows, a NaN in the second | already refused with the first row untouched: the case was missing from O07, not from the operator |

**Failure first.** `6ba2a6f` holds only tests and the two new cases. It was pushed alone:
[run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655) failed, as it had locally.

| Job | Result on `6ba2a6f` |
|---|---|
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)` | failed at the oracle's `--check`: "rms_norm: 0.0 is 16777215.0 steps away". The five steps after it were skipped |
| `minimum-rust`, Rust 1.81 | failed: `bdd_o03_rms_norm`, left `(14, 6181, 1518, 0)`, right `(15, 6183, 1518, 1)`; `bdd_o04_swiglu`, left `(5, 6167, 4, 0)`, right `(6, 6169, 4, 1)`; `fixture_has_only_known_lines`, 135 lines for 137. 6 other tests passed, O07 among them |
| `wasm-test` | failed in the tests of the operators; the other test programs passed. Under WASI the log does not name the tests |
| `lint`, `wasm-check` | passed |
| `python3 scripts/tests/test_operator_oracle.py`, local | failed with the oracle's message above. In CI it was skipped, like the Rust tests of both `test` jobs, after the failed step |

**After the corrections**, at `f0b811b`:

| Check | Result |
|---|---|
| "Core correctness", push [51653956752](https://github.com/jeremienunez/tacosGPU/actions/runs/51653956752) and pull request [51654041178](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) | six jobs passed in each |
| `test (ubuntu-24.04)`, x86-64 | "Operator oracle: matches 137 lines. Largest distances: add 0.500, exp 0.500, exp values 272875, rms_norm 2.397, softmax 0.708, sqrt 0.500, sqrt values 261152, swiglu 2.210."; the test of the oracle passes; registry 39 mapped, 12 future, 51; layout 84 files; O01 to O07 pass |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same lines and counts: the oracle writes the same 137 lines there, and the Rust tests find the same words |
| `wasm-test`, `wasm32-wasip1` under Node.js | 9 tests of the operators pass, O03, O04 and O07 among them |
| `minimum-rust`, Rust 1.81.0 | the same 9 tests pass |
| `lint`, `wasm-check` | passed |
| the 16 wrong values above, given again to the checks | 16 refused, each with a sentence that names what is wrong |
| local: oracle `--check`, its test, registry, oracle check, ICM, layout, `git diff --check`, formatting, Clippy, workspace tests with Rust 1.95.0 and 1.81.0, `wasm32-unknown-unknown`, WASI tests under Node.js, release build, both benchmark smoke runs | all passed; the smoke runs print `"equal":true` |

The tests of `6ba2a6f` are unchanged since that commit: nothing was relaxed to make them
pass. The fixture has two lines more and no earlier word differs. The largest measured
distances are those of the first delivery, digit for digit.

**The same faults from end to end.** Seven faults were put one at a time in the second
writing of the operators, [operator_mirror.py](../../../scripts/operator_mirror.py), in a throwaway copy, and the fixture
was written again with `--write`:

| Fault in the second writing | On `127f3fd` | On `f0b811b` |
|---|---|---|
| none | 135 lines written | 137 lines written |
| square root: the negative root | stopped, but by the normalization, which uses the root | stopped: "is not a positive root" |
| exponential: NaN instead of infinity above 89 | Python error raised by the gated activation, which uses the exponential | stopped: "is not zero or a positive number" |
| normalization: 5 where the value is zero | **written** | stopped: "has the wrong sign or is not zero" |
| gated activation: 5 where the gate or the other value is zero | **written** | stopped, same sentence |
| softmax: last probability missing | **written** | stopped: "3 results for 4 values" |
| softmax: every probability 1e-6 too high | stopped by its allowance | stopped earlier: "a probability is not between 0 and 1" |
| addition: 1 + 2^-24 rounded to the odd float | **written** | stopped: "is a tie rounded to the odd float" |

Four wrong fixtures were written by the reviewed code without a word. None is now.

**The new cases of O07 can fail.** Three faults were put one at a time in a throwaway
copy, each moving a check from before the first write to the loop that writes:

| Fault | Tests of `127f3fd` | Tests of `d8e4678` | Tests of `1aa7b65` |
|---|---|---|---|
| none | pass | pass | pass |
| normalization: values checked row by row | **pass** | O07 fails: the two first words are no longer those of 3 and 4 | O07 fails |
| normalization: gain checked value by value | not run | O07 fails: `NonFiniteInput` comes where `InvalidScale` is expected | O07 fails |
| gated activation: other row checked value by value | not run | **pass** | O07 fails: the first value is written |

The first line in bold is the gap that the review named. The second is the same gap in
another operator, found by looking for it: O07 gave the other row of the gated
activation a bad value in first place only. `1aa7b65` adds the case with the bad value
second. The softmax and the addition already had it.

A first run of these faults shared its build folder with the repository. The
repository's own tests, run next with that folder, used the library built from the
faulty copy and O07 failed on correct code. The source was intact and the tests pass
with the repository's folder. The faults were run again in a folder used by nothing
else: the table is that run.

Limits of this correction:

- The loss under the smallest normal float is stated and checked; it is not removed.
  The operators keep the order of the reference runtime's scalar code.
- The new bound, the stated steps plus 2^-150 times the gain, is checked on the values
  of the oracle like the others. Five values are in that regime: one of the case
  `subnormal_values` and the four of the two cases of the review. It is not proved for
  every input.
- The end-to-end faults and the faults of O07 are one-time local runs. CI holds the
  tests they justify, not the faults.

## Second review, `5daa974` to `318f536`

The owner's review of [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) at `f5a86fe`: the oracle still accepted two wrong
results when the fixture is written again. All runs are of 2026-12-24.

**Reproduced on `f5a86fe`**, wrong values given to the checks:

| Wrong value | Result before |
|---|---|
| exp(0) = 0.99999994, and the same for -0 | accepted, both |
| gate -89, other value 1: -1.4e-45, then -7e-37 | accepted, both |
| gate -88.73, other value 1: -1.4e-45 | accepted |
| gate -1e30, other value 1e30: -1e-7 | accepted |
| same kind: exp(-104.5) and exp(-1000) = 1.4e-45 | accepted, both |
| same kind: 1.4e-45 for a score 200, then 104.5, under the largest | accepted, both |
| same kind: exp(1e30) = the largest float | Python error, not a refusal |
| same kind: exp(-1e30) = 1.4e-45; exp(89.5) = the largest float | already refused, by the distance |

**Failure first.** `5daa974` holds only tests and was pushed alone: runs
[51657165522](https://github.com/jeremienunez/tacosGPU/actions/runs/51657165522) and [51657175074](https://github.com/jeremienunez/tacosGPU/actions/runs/51657175074) failed. On x86-64 and on native ARM64 the
test of the oracle stops on its first new assertion, "AssertionError: 0.0": the float
under 1 is accepted for exp(0). The four other jobs passed: no Rust code or fixture
is concerned.

**After the corrections.**

| Commit | Check | Result |
|---|---|---|
| `59fde40`, the two corrections as written | the six wrong values of the review, local | six refused: "exp(0) must equal 1", "has the wrong sign or is not zero" |
| `59fde40` | `operator_oracle.py --check`, local | matches 137 lines, same largest distances |
| `59fde40` | the test of the oracle, local | passes the assertions of the review; stops on the first of the same kind, "AssertionError: -104.5", as expected before `318f536`. No CI run exists on this commit alone: it was pushed with the next |
| `318f536` | the thirteen wrong values above, local | thirteen refused |
| `318f536` | "Core correctness", push [51657887884](https://github.com/jeremienunez/tacosGPU/actions/runs/51657887884) and pull request [51657892859](https://github.com/jeremienunez/tacosGPU/actions/runs/51657892859) | six jobs passed in each: the test of the oracle passes on x86-64 and native ARM64, the oracle matches 137 lines on both, O01 to O07 pass on the three architectures and with Rust 1.81 |

**The same faults from end to end**, one at a time in the second writing of the
operators, in a throwaway copy, then `--write`:

| Fault in the second writing | On `f5a86fe` | On `59fde40` | On `318f536` |
|---|---|---|---|
| none | 137 lines written | 137 lines written | 137 lines written |
| exponential: the float just under 1 at zero | **written** | stopped: "exp(0) must equal 1" | stopped |
| gated activation: 2^-149 in size instead of zero for a gate at -88.73 or under | **written** | stopped: "has the wrong sign or is not zero" | stopped |
| exponential: 2^-149 instead of zero under -104 | stopped, on minus infinity only | stopped, on minus infinity only | stopped: "past the ends of the range" |
| softmax: 2^-149 instead of a probability of zero | **written** | **written** | stopped |

One assertion of the tests of `5daa974` was wrong: it required a distance of exactly 0
for the right result of a softmax, where the check returns a share of the allowance.
It is corrected in `318f536` to require that the right result is accepted. It is the
only line of those tests that changed.

How the two holes were left: the first correction looked for wrong signs, zeros, NaN,
counts, ties and sums. It did not go through the results that the page fixes exactly
and ask of each check whether it requires that exact value. That list is now made: 1 at
zero, zero and infinity past the ends, a zero for a gate at -88.73 or under, a
probability of zero more than 104 under. Each has its check and its test.

Limits: between -88 and -88.73 only the distance to zero is stated, as before: the
last gate whose exponential is finite is about -88.72283, and its result is not zero.
In the sweeps the exact requirements apply to the one value in 16 that is compared.

## After the merge of the correction, 2026-12-24

[Pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) was merged into the feature branch as `b0b496e` at 20:15 UTC, on the
owner's word. Its tree is the tree of `eefcc50`, the head that had been checked. The
validations of pull request 14 were run again on `b0b496e`:

| Check | Result |
|---|---|
| "Core correctness", push [51659782524](https://github.com/jeremienunez/tacosGPU/actions/runs/51659782524) and pull request [51659791342](https://github.com/jeremienunez/tacosGPU/actions/runs/51659791342) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)` | the oracle matches 137 lines on both, with the same largest distances; its test passes; O01 to O07 pass |
| `wasm-test`, `minimum-rust` | O01 to O07 pass as `wasm32-wasip1` under Node.js and with Rust 1.81.0 |
| `lint`, `wasm-check` | passed |
| local, one run at low priority on the owner's VM: registry, oracle check, ICM, layout and its test, the oracle of the operators and its test, the memory plan and its test, `git diff --check`, formatting, Clippy, workspace tests with Rust 1.95.0 and 1.81.0, `wasm32-unknown-unknown`, WASI tests under Node.js, release build, both benchmark smoke runs | 19 commands, all passed; the smoke runs print `"equal":true` |

The owner merged the feature into `main` as `f041b0b` at 20:31 UTC. The tree of `main`
is the tree of `b0b496e`, and "Core correctness" passed on it with its six jobs:
[run 51662075689](https://github.com/jeremienunez/tacosGPU/actions/runs/51662075689).
