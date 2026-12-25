# TG-004 validation — the embedding lookup and the rotary positions

Tested revision, 2026-12-24, branch `feature/tg-004-embedding-rope`: `4b04464`, on
GitHub runners and on one local machine. `4b04464` is the commit that added this
record with its local results; the section on CI was written after its runs.

## CI on native runners

`Core correctness` passed for `4b04464` with rustc 1.100.1: [run 51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) on the
push and [run 51680842878](https://github.com/jeremienunez/tacosGPU/actions/runs/51680842878) on the pull request, six jobs each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the oracle reproduces the 268 lines of the fixture, with the largest distances of the local run, and its test passes; the oracle of the first slice still matches its 137 lines; registry (46 mapped, 12 future, 58), layout (100 files), ICM; P01 to P07 and the two tests of the fixture pass, with the 37 older mapped tests; release build and both smoke runs |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The oracle, in Python on ARM64, writes the same 268 lines; the Rust tests find the same words |
| `wasm-test` | the nine tests of `tests/positions.rs` pass as `wasm32-wasip1` under Node.js, with the other core tests |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, P01 to P07 included |

The same file of expected words is found on x86-64, ARM64 and WASM32: that is the claim
of the [positions page](../../../docs/POSITIONS.md), and these runs are its evidence.

## Local environment

Linux 6.12 x86-64, commands pinned to 2 cores at low priority. rustc and cargo 1.95.0,
rustc 1.81.0 for the declared minimum version, Python 3.9.25, Node.js 26.15.1 for the
WASI runner. Offline, locked dependencies.

## Local results, on the tree of `4b04464`

One run of 21 commands, all passed.

| Command | Result |
|---|---|
| `python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv` | matches 268 lines. Largest distances: angle 0.229, cos 0.500, ln 0.500, magnitude 0.780, rotate 0.586, sin 0.500, step between pairs 0.446, table 1.044; 130,584 swept values for the logarithm, 116,558 for the sine and for the cosine |
| `python3 scripts/tests/test_position_oracle.py` | passed |
| `python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv` | matches 137 lines, with the largest distances of the first slice: its exponential is split in two functions and gives the same words |
| `python3 scripts/tests/test_operator_oracle.py` | passed |
| `python3 scripts/check_bdd.py` | 46 mapped Rust tests, 12 future scenarios, 58 total |
| `python3 scripts/check_oracle.py`, `check_icm.py`, `check_layout.py`, `tests/test_layout.py` | passed; 100 code files within 200 lines |
| `python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv`, `tests/test_model_memory.py` | 11 lines identical; passed |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning |
| `cargo test --workspace --locked --offline` | 17 + 9 + 4 + 9 + 9 tests, 1 benchmark test and 1 doctest passed; 2 ignored (G01 and M08 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | the same core tests passed, the 9 of the positions included |
| `cargo build --workspace --release --locked --offline` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |

The nine tests of `tests/positions.rs` are `bdd_p01_logarithm`, `bdd_p02_sine_cosine`,
`bdd_p03_position_tables`, `bdd_p04_pinned_model_table`, `bdd_p05_rotation`,
`bdd_p06_embedding_lookup`, `bdd_p07_refusals`, `fixture_has_only_known_lines` and
`drawn_bytes_are_the_documented_ones`.

## Two writings, one result

The Python oracle and the Rust code were written apart from the definitions of the
[positions page](../../../docs/POSITIONS.md). The oracle wrote the fixture before any Rust code existed.
The first run of the Rust tests found every word, with no change on either side.

Before writing a word, the oracle compares it with exact arithmetic on fractions, and
stops if it is not the word that exact arithmetic fixes: every single value, one value
in 16 of the sweeps, every plan, angle, entry and rotated value.

## Deliberate faults in the Rust code

103 faults were put one at a time in a throwaway copy, with a build folder of its own,
and `cargo test -p tacosgpu-core --test positions` was run on each. The script is not
part of CI. 93 faults are in the code and 10 in the fixture.

| Where | Faults | Caught by |
|---|---|---|
| logarithm: 6 terms, zero returned as it is, negative value accepted, lower part of ln 2 dropped, ln 2 in one constant, sum added before the upper part, factor 2 forgotten, wrong denominators, exponent off by one, `m` halved without raising `e`, `m` never halved | 11 | P01; P03, P04 and P05 too for four of them |
| logarithm: 12 terms, 9 terms | 2 | none: see below |
| quarter turns: first, second or third word of 2/π altered, 128 digits only, window one digit off, half not added, quarter turns read one digit low, leading digit of `m` forgotten, lower word not brought in, π/2 as a 32-bit float | 10 | P02; P03 for six of them, P04 and P05 for five |
| quarter turns: fourth word of 2/π altered, 192 digits only | 2 | none: see below |
| sine and cosine: 5 or 7 terms for the sine, 6 or 8 for the cosine, wrong denominators, sign of the second quarter, third and fourth quarters swapped, sign of a negative angle, 0 and 1 for an infinity, part of a turn rounded to 32 bits | 10 | P02; P03 and P05 for five of them, P04 for four |
| sine and cosine: 9 or 8 terms for the sine, 10 or 9 for the cosine, quarter turns taken away from 1 on | 5 | none: see below |
| plan, values: exponent -1 / head, exponent kept in 64 bits, step from the 32-bit logarithm, speed taken for the factor, magnitude of 1 with an extension | 5 | P03; P04 and P05 for three of them, P07 for one |
| plan, refusals: odd head, base of 1, infinite base, three largest factors, context of zero accepted; factor of 1 refused; base looked at before the head | 7 | P07; P03 for the factor of 1 |
| extension: 16 turns, 2 turns, π forgotten, either pair made whole the wrong way, first pair not held at 0, last pair held at `head`, not held, or held at the last pair of the head; magnitude in one step, with 0.2, or from the speed | 12 | P03; P04 and P05 for seven of them |
| extension: first pair cut towards zero | 1 | none: see below |
| table: step applied before the first pair, sine before cosine, sine without the magnitude, angles swapped, mix written another way, no least width, mix not held at 1 or at 0, any length accepted, position kept in 64 bits, speed forgotten | 11 | P03; P04 and P05 for eight of them |
| rotation, values: sum for a difference, turn the other way, 64 bits rounded once, neighbouring values paired | 4 | P05; P07 for two of them |
| rotation, refusals: table, values or result not checked, values looked at before the table, partial rows, odd table or no value accepted | 7 | P07 |
| embedding: output length not compared, no token accepted, tokens not checked before writing, only the first token checked | 4 | P07 |
| embedding: every token reads the first one's row, rows written in reverse order | 2 | P06 |
| fixture: one word altered in two logarithms, a sine, a cosine, the pairs of the model, a table and a rotation; one fingerprint altered; last line removed; all lines removed | 10 | the test of that kind; `fixture_has_only_known_lines` for the removals |

93 make at least one test fail. The 10 others change no result:

| Fault | Why no test can see it |
|---|---|
| sum of the logarithm of 12 terms, or of 9 | 0 float of 2,139,095,039 has another word, for 12, 11, 10 and 9 terms |
| fourth word of 2/π altered; 192 digits of 2/π | 0 float has another sine or cosine |
| sum of the sine of 9 terms, or of 8 | 0 float has another sine |
| sum of the cosine of 10 terms, or of 9 | 0 float has another cosine |
| quarter turns taken away from 1 on instead of 0.5 | 0 float has another sine or cosine |
| first pair of the change cut towards zero instead of down | the two differ only for a pair under zero, and that pair is brought to a positive zero either way |

## The complete pass

The counts above come from one throwaway program, run once on two cores in 12 minutes
38 seconds. It gives each of the 2,139,095,039 positive finite 32-bit floats to the
logarithm, the sine and the cosine of the core, copied word for word, and to the same
functions with one line changed. The copies are the functions of the crate: they give
the fingerprints of the fixture's sweeps of the logarithm, of the sine and of the cosine
over the positive floats. A negative angle has the sine of its
size with the other sign, and the same cosine.

| Changed line | Floats with another word |
|---|---|
| logarithm, sum of 6 terms | 2,408 |
| logarithm, sum of 9, 10, 11 or 12 terms | 0 |
| logarithm, ln 2 in one constant | 2: `3c413d3a`, `41178feb` |
| logarithm, sum added to the upper part first | 3: the same two and `6f31a8ec` |
| sine, sum of 7 terms | 22 |
| sine, sum of 8 or 9 terms | 0 |
| cosine, sum of 8 terms | 1: `4ecd11c7` |
| cosine, sum of 9 or 10 terms | 0 |
| 192 digits of 2/π; fourth word altered; quarter turns from 1 on | 0 |

No sine or cosine of a float other than zero is a zero, and none is outside -1 to 1.

Where a line changes a word, values are in the fixture: two of the 2,408, the three
floats of the logarithm, two of the 22, the one of the cosine. Where no float changes,
the line is a margin: the last four terms of the logarithm's sum, the last two of the
sine's and of the cosine's, the fourth word of 2/π. They are kept, and the decision is
the owner's: the simpler forms give the same words.

The same program compared the three functions with those of the C library of this
machine, as a local observation only: the logarithm differs on 416,909 floats, the sine
on 14,681,405 and the cosine on 14,104,821, never by more than one word. It does not
say which of the two is nearer to the exact value.

## Faults in the second writing

71 faults were put one at a time in the Python second writing, in the same throwaway
copy, and the fixture was written again with `--write` each time. This asks the
oracle's own checks, not the committed fixture, to stop a second writing that is wrong.

| Outcome | Checks as first written | Checks as delivered |
|---|---|---|
| stopped, with a sentence that names the value | 59 | 67 |
| written, the same 268 lines | 4 | 4 |
| **written, with other lines** | **8** | **0** |

The 8 that were written, and what stops each now:

| Fault in the second writing | Lines that changed | Now |
|---|---|---|
| sum of the logarithm stopped at s¹¹/11 | 4 logarithms | stopped: "ln(1.250850796699524) = 0.22382394969463348 is not the nearest float" |
| lower part of ln 2 dropped | 2 logarithms, the sweep | stopped: "is not the listed word c08e1590" |
| ln 2 in one constant | 2 logarithms | stopped, same sentence |
| π/2 as a 32-bit float | 12 sines, 8 cosines, the six sweeps, 26 tables, both lines of pairs, 4 rotations | stopped: "sin(0.5000000596046448) … is not the nearest float" |
| sum of the sine stopped at r⁹/9! | 2 sines, the six sweeps, 1 table, 1 rotation | stopped: "sin(2.48638916015625) … is not the nearest float" |
| sum of the sine stopped at r¹³/13! | 2 sines | stopped, same sentence |
| sum of the cosine stopped at r¹⁴/14! | 1 sine | stopped: "sin(1720247168.0) … is not the nearest float" |
| magnitude reached in one step | 2 tables | stopped: "plan: magnitude: 1.2484906911849976 is not 1.248490571975708" |

Each of the 8 stayed inside the distances that the page states, which is why a check of
distances let it through. The committed fixture would have refused each of them under
`--check`, and the Rust tests would have failed on the file; the oracle alone did not.

The 4 that change no line are margins that the complete pass names: a sum of 12 terms
for the logarithm, of 9 for the sine, of 10 for the cosine, and the fourth word of 2/π.

The other 59 are stopped by both: a zero, a NaN or a sign that the page fixes; a wrong
whole pair; an angle, an entry or a rotated value that is not the word of the same
operations on fractions; a missing value; a row of the table read at the wrong place.

**Tests first.** 17 values one word off were given to the checks as first written: 13
were accepted, and the test of the oracle stopped on the first, "AssertionError:
0x3f317217", the float under ln 2. With the checks as delivered the 17 are refused and
the test passes. The fixture did not change: the oracle finds its 268 lines again, with
the same largest distances.

**What the stricter checks showed.** Three logarithms of the fixture are not the
nearest float:

| Value | Its logarithm | Nearest float | Distance of the logarithm |
|---|---|---|---|
| `3c413d3a` | `c08e1590` | `c08e158f` | 0.5000000006 step |
| `41178feb` | `400fe5e8` | `400fe5e7` | 0.5000000003 step |
| `6f31a8ec` | `42845a88` | `42845a89` | 0.5000000009 step |

The Rust code and the second writing give the same word there, and it is one of the two
floats around the exact value, as stated. The oracle lists the three and requires
their words. They are the floats that the complete pass had found for another reason:
adding the sum to the upper part first gives the nearest float for the three, and ln 2
in one constant for the first two.

Three faults of the first list changed nothing by construction: they moved a result to
the next 64-bit float, which is rounded back to the same 32-bit word. They were written
again to move it to the next 32-bit float, and tried on both versions of the checks. A
fourth, a multiplication by a speed of 1 left out, was removed.

## Limits of this evidence

- The stated distances hold on the values of the oracle. They are not proved for every
  input. The complete pass compares writings of the same function with each other, not
  with exact arithmetic.
- That the nearest float comes is required on the values that the oracle compares, and
  nowhere else. In the sweeps that is one value in 16: a second writing that is wrong
  only on the 15 others changes a fingerprint, which `--check` refuses, but `--write`
  would record it.
- WASM32 is run under Node.js with WASI, not in a browser.
- No model file is read. That these functions, put together, give the logits of the
  pinned model is not shown here: it is the subject of TG-006.
- No value is compared with the reference runtime, whose logarithm, sine and cosine are
  those of the C library of each platform.
- No speed is measured.
- The complete pass and both series of faults are one-time local runs. CI repeats none
  of them; it holds the values and the cases that they produced.

## Review of pull request 16, `0754e44` to `e11d5b7`

The owner's review of `ca12db9` named two faults, both P3. Each was reproduced first, on
a throwaway copy of that commit with its own build folder.

**Reproduced.**

- The second writing gives the plan of a head of 8 and the base `3f800001` the step
  `3f800000`. The exact power is 1 - 2.98023202e-8, 0.49999996 step under 1: the float
  nearest to it is 1. The exact check stopped on "plan: step 1.0 is
  0.49999996274710035 steps away". A head of 128 with the same base was refused too.
- With `if !(y0.is_finite() && y1.is_finite())` reduced to its first half in
  `rotation.rs`, `cargo test --test positions` passed. With the control of the second
  writing kept for the first result of each pair only, its whole test passed.

**Tests first.** `0754e44` holds tests alone. [Run 51766377252](https://github.com/jeremienunez/tacosGPU/actions/runs/51766377252) on it failed on both
Linux runners at the test of the oracle, on the line quoted above. `lint`, `wasm-check`,
`wasm-test` and `minimum-rust` passed there: the new case of the rotation passes on the
reviewed code, where the control exists. Its failure is shown by the fault, below.

**One part of each compound control removed.** On the copy, one part at a time, judged
by `cargo test --test positions` for the Rust code and by the whole test of the oracle
for the Python files.

| Where | Faults | Fail a test | Pass every test |
|---|---|---|---|
| Rust code, at `ca12db9`: plan, rotation, lookup, logarithm | 16 | 15 | 1: the second result of a pair is not checked |
| Second writing, at `ca12db9`: the same, and the sine and cosine | 18 | 16 | 2: the second result of a pair is not checked; a NaN is not returned at once by the logarithm |
| Exact checks of the oracle, at `3ffe10b` | 19 | 7 | 12 |

Some faults of the Python files stop the test with an error of Python and not with a
failed assertion; the test fails either way.

- The fault of the rotation is the one of the review. With the tests of `0754e44` it
  fails `bdd_p07_refusals` and the new line of the refusals in the Python test.
- The fault of the logarithm changes nothing in the second writing: without the test,
  the NaN goes through the sums and comes out a NaN, and the oracle writes every NaN
  as one word. For five NaN words, negative and signalling ones among them, the result
  is `7fc00000` with the test and without it. In the Rust code the same fault fails
  `bdd_p01_logarithm`: there the sums start from the bits of the value.
- Of the 12 of the exact checks, 9 are implied by the comparison of words that follows
  them: the range and the distance of the step; finite entries of a table; a logarithm
  that is not zero and has the right sign; a sine or a cosine that is finite, between
  -1 and 1, not zero and of the right sign. Each check, with the part removed, was
  given wrong values aimed at that part, on the values and the plans of the oracle:
  1,989 wrong values, all still refused.
- The 3 others had no test: `e11d5b7` adds them, and the three faults then fail the
  test. They are that a rotated result is finite, that the entries of a table are
  within the stated 3 steps, and that its angles are within their stated allowance.

Of the 53 parts, 43 now fail a test and 10 change nothing that was tried.

**Four more faults, for the two additions to the tests of the two writings.**

| Fault | Tests of `3db4b8c` | Of `1638cf4` | Of `ed95faa` |
|---|---|---|---|
| Rust: results checked in the first row only | pass | P07 fails | P07 fails |
| Second writing: the same | pass | fails | fails |
| Rust: a step of exactly 1 becomes the float under 1 | pass | pass | P03 fails |
| Second writing: the same | fails | fails | fails |

**Plans at the edges.** To look for other right results refused at an edge, 495 plans
were given to the second writing and then to the exact check: heads of 2, 4, 8, 128 and
1024; eleven bases from one word over 1 to the largest float; no extension, and eight
extensions with factors from 1 to the largest accepted one and trained contexts of 1,
4096, 8192 and 4,294,967,295.

| | Check of `ca12db9` | Corrected check |
|---|---|---|
| accepted | 370 | 380 |
| refused: a step of exactly 1 | 72 | 0 |
| refused: a pair where the speed changes is not the exact whole number | 53 | 115 |

The 72 are 8 pairs of head and base, each with no extension and with the 8 extensions.
Ten are now accepted: the 8 without an extension, and 2 with one, for a head of 1024
and the base `3f800040`. For the 4 of them whose head is 128 or under, the tables at
positions 0, 1, 32767 and 4,294,967,295 pass the check of the tables. The 62 others are
refused further on, with the 53: their bases are within 64 words of 1, and the pair
that differs is 5,139,077 or more in size. Computed in `f32`, it is a few units from
the whole number of exact arithmetic. In 99 plans it is the first pair, and both values
are past the last pair of the head; in 16 it is the second, and both are under 0. No
table depends on either. This is not corrected: see the [delivery record](04-delivery.md).

**Local run, on the tree of `3ffe10b`.** The 21 commands of the section "Local results"
pass again, run once, on two cores at the lowest priority: registry, layout and ICM
checks; both oracles write their fixtures again, 137 and 268 lines, and their tests
pass; formatting and Clippy; `cargo test` with 17, 9, 4, 9 and 9 tests, the benchmark
test and the doctest; the release build and both benchmark smoke runs; both WASM32
targets, with the 9 tests of the positions under Node.js; Rust 1.81. `e11d5b7` changes
the test of the oracle only: that test passed again.

**CI.** Runs [51768635916](https://github.com/jeremienunez/tacosGPU/actions/runs/51768635916) and [51768686187](https://github.com/jeremienunez/tacosGPU/actions/runs/51768686187) passed on `3ffe10b`, and runs [51771092396](https://github.com/jeremienunez/tacosGPU/actions/runs/51771092396) and
[51771101152](https://github.com/jeremienunez/tacosGPU/actions/runs/51771101152) on `e11d5b7`, six jobs each. In the log of the last one, the oracle writes
the 268 lines again and its test passes on x86-64 and on native ARM64;
`bdd_p03_position_tables` and `bdd_p07_refusals` pass on x86-64, on native ARM64, as
`wasm32-wasip1` under Node.js and with Rust 1.81.0.

**Limits of this section.** The series of faults and the 495 plans are one-time local
runs on a copy: CI holds the cases that they produced, not the series. The 9 parts said
to be implied are shown on the values of the oracle, not proved for every float. The
oracle still refuses the 115 plans above.

## After the merge of the correction, 2026-12-25

[Pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17) was merged into the feature branch as `d46cc55` at 10:54 UTC, on the
owner's word. Its tree is the tree of `3539b2c`, the head that had been checked. The
validations of pull request 16 were run again on `d46cc55`:

| Check | Result |
|---|---|
| "Core correctness", push [51773725607](https://github.com/jeremienunez/tacosGPU/actions/runs/51773725607) and pull request [51773730204](https://github.com/jeremienunez/tacosGPU/actions/runs/51773730204) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)` | both oracles match on both, 137 and 268 lines, with the same largest distances; their tests pass; P01 to P07 pass |
| `wasm-test`, `minimum-rust` | P01 to P07 pass as `wasm32-wasip1` under Node.js and with Rust 1.81.0 |
| `lint`, `wasm-check` | passed |
| local, one run at low priority on the owner's VM: the 21 commands of the section "Local results" | all passed; both oracles write their fixtures again; the smoke runs print `"equal":true` |

The owner merged the feature into `main` as `a8f4606` at 11:05 UTC. The tree of `main`
is the tree of `d46cc55`, and "Core correctness" passed on it with its six jobs:
[run 51775021335](https://github.com/jeremienunez/tacosGPU/actions/runs/51775021335). For some minutes after the merge that run was not listed, so the
workflow was also started by hand on `main`: [run 51775980700](https://github.com/jeremienunez/tacosGPU/actions/runs/51775980700), six jobs passed. In
the log of the first, both oracles match on x86-64 and on native ARM64, and the nine
tests of the positions pass on both.
