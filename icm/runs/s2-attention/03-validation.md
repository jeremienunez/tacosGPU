# TG-004 validation — the grouped-query attention

Tested revision, 2026-12-25, branch `feature/tg-004-attention`: `f5ebccd`, on GitHub
runners and on one local machine. `f5ebccd` is the commit that added this record with
its local results; the section on CI was completed after its runs.

## CI on native runners

`Core correctness` passed for `f5ebccd` with rustc 1.100.1: [run 51788325038](https://github.com/jeremienunez/tacosGPU/actions/runs/51788325038) on the
push and [run 51788412675](https://github.com/jeremienunez/tacosGPU/actions/runs/51788412675) on the pull request, six jobs each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the oracle reproduces the 54 lines of the fixture, with the largest distances of the local run, and its test passes; the oracles of the two earlier slices still match their 137 and 268 lines; registry (52 mapped, 12 future, 64), layout (108 files), ICM; C01 to C06 and the test of the fixture pass, with the 46 older mapped tests; release build and both smoke runs |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The oracle, in Python on ARM64, writes the same 54 lines; the Rust tests find the same words |
| `wasm-test` | the seven tests of `tests/attention.rs` pass as `wasm32-wasip1` under Node.js, with the other core tests |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, C01 to C06 included |

The same file of expected words is found on x86-64, ARM64 and WASM32: that is the claim
of the [attention page](../../../docs/ATTENTION.md), and these runs are its evidence.

The three feature commits had passed the same six jobs before this record was written,
on the push of `04556dc`: [run 51785621604](https://github.com/jeremienunez/tacosGPU/actions/runs/51785621604).

## Local environment

Linux 6.12 x86-64, commands pinned to 2 cores at low priority. rustc and cargo 1.95.0,
rustc 1.81.0 for the declared minimum version, Python 3.9.25, Node.js 26.15.1 for the
WASI runner. Offline, locked dependencies.

## Local results, on the tree of `f5ebccd`

One run of 23 commands, all passed.

| Command | Result |
|---|---|
| `python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv` | matches 54 lines. Largest distances: scale 0.792 step; score 0.415, softmax 0.659 and mix 0.601 of their allowances; in the chains, rms_norm 2.399 steps and rotate 0.632 of its allowance |
| `python3 scripts/tests/test_attention_oracle.py` | passed |
| `python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv` | matches 137 lines, with the largest distances of the first slice |
| `python3 scripts/tests/test_operator_oracle.py` | passed |
| `python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv` | matches 268 lines, with the largest distances of the second slice |
| `python3 scripts/tests/test_position_oracle.py` | passed |
| `python3 scripts/check_bdd.py` | 52 mapped Rust tests, 12 future scenarios, 64 total |
| `python3 scripts/check_oracle.py`, `check_icm.py`, `check_layout.py`, `tests/test_layout.py` | passed; 108 code files within 200 lines |
| `python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv`, `tests/test_model_memory.py` | 11 lines identical; passed |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning |
| `cargo test --workspace --locked --offline` | 7 + 17 + 9 + 4 + 9 + 9 tests, 1 benchmark test and 1 doctest passed; 2 ignored (G01 and M08 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | the same core tests passed, the 7 of the attention included |
| `cargo build --workspace --release --locked --offline` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |

The seven tests of `tests/attention.rs` are `bdd_c01_score_scale`,
`bdd_c02_shares_of_one_head`, `bdd_c03_attention`, `bdd_c04_shared_heads`,
`bdd_c05_chain_of_a_block`, `bdd_c06_refusals` and `fixture_has_only_known_lines`.

Clippy was run a second time after the sources were touched, so that it could not
answer from an earlier run: both crates were checked again, without a warning.

## Two writings, one result

The Python oracle and the Rust code were written apart from the definitions of the
[attention page](../../../docs/ATTENTION.md). The oracle wrote the fixture before any Rust code existed.
The first run of the Rust tests found every word of the 46 lines that the fixture had
then, with no change on either side; the 8 lines added since were found without a change
to the Rust code.

Before writing a word, the oracle compares it with exact arithmetic on fractions, and
stops if it is not the word that exact arithmetic fixes: 13 scales, the 101 shares of 21
cases, the 4,154 values of 18 cases and the 4,096 values of the 2 chains, with every
score and every share that they are built from.

## Deliberate faults in the Rust code

88 faults were put one at a time in a throwaway copy, with a build folder of its own,
and `cargo test -p tacosgpu-core --test attention` was run on each. The scripts are not
part of CI. 76 faults are in the code and 12 in the fixture. All 88 make at least one
test fail.

| Where | Faults | Caught by |
|---|---|---|
| shape, refusals: each count of zero accepted, heads that do not divide accepted, only more heads of keys than heads refused, length of a row not checked or checked on the row of keys, overflow looked at before the shape | 8 | C06 |
| scale: no square root, not inverted, root of the number of heads, root of the row of queries, root of the inverse | 5 | C01; C02, C03 and C05 for four of them |
| lengths of the rows of queries and of keys exchanged | 2 | every scenario |
| shared head: in turn and not in order, divided by the heads of keys, always the first, always the last, not multiplied by the size of a head, rounded up | 6 | C02, C03, C04 and C05 |
| sum of products: kept in 32 bits, products in 64 bits, sum that starts at a negative zero | 3 | C03; C02 and C05 for two of them |
| score: additions from the last value, two half sums, no scale, the scale twice, divided by the root, the query scaled first, the first head of queries or of keys for every head, the key of the head of queries, tokens read from the last | 10 | C02; C03 and C05 for nine of them |
| score, refusals: an infinite score, a NaN score, or neither refused | 3 | C06 |
| shares: no softmax, softmax twice | 2 | C02, C03 and C05 |
| shares, refusals: head not refused first, never refused, or refused after the lengths; queries or keys not looked at; values looked at before the lengths; only the head that is read looked at | 7 | C06 |
| lengths: queries, keys or shares not checked, or only refused when too short; no key accepted; keys that are not whole rows accepted | 6 | C06 |
| attention: shares of the first head for every head, shares computed once, values of the first head of values or of the head of queries, the same value for each result, values of the next token, neighbouring values, tokens mixed from the last, shares in the other order, heads written or computed from the last, plain mean, shares cleared on return | 13 | C03; C05 for ten of them, C04 for six |
| attention, refusals: values not as many as the keys, or output not as long as the queries, accepted or refused only when too short; rows not checked; queries, keys or values not looked at; values looked at before the lengths; an infinite result, or any result, not refused | 11 | C06 |
| fixture: one word altered in a scale, in two cases of the shares and in an attention; one fingerprint altered in an attention and in each chain; one given value altered; last line removed; one scale removed; one line written twice; all lines removed | 12 | the test of that kind; `fixture_has_only_known_lines` for the four counts |

A first run of 77 faults in the code had left 2 uncaught, as the
[implementation record](02-implementation.md#found-by-the-deliberate-faults) tells: the root of the
inverse, which heads of 6 and 7 values now catch, and a refusal moved after the scale,
which changes no result and was withdrawn from the list.

## Faults in the second writing and in the exact checks

103 faults were put one at a time in the Python files, in a second throwaway copy, and
the [test of the oracle](../../../scripts/tests/test_attention_oracle.py) was run on each. All 103 make it
fail.

| Where | Faults |
|---|---|
| second writing: the shape and its scale, the sum of products, the shared head, the scores, the refusals and their order, the mix | 40 |
| exact checks: the comparison of words, the rounding to 64 bits, the 64-bit sum, the allowance of a sum, the scale and where its distance is required, the shared head, the scores, the exponentials, the inverse of the sum, the shares, the range of a mixed value, what a check returns | 46 |
| program: a kind of line not checked, a step of the chain not checked or computed otherwise, the file read without a bound, `--check` with `--write`, a difference not refused, no argument | 17 |

A first run of 99 faults had left 7 uncaught; the
[implementation record](02-implementation.md#found-by-faults-in-the-second-writing) tells what each one
showed. Two of the 99 were controls implied by a later one, which were removed; six
faults were added, on the size rounded first and on where the distance of the scale is
required.

The 40 faults of the second writing were also tried another way: the oracle was asked
to write its fixture with each one in place, so that its own checks, and not the
committed fixture, had to stop it.

| Outcome | Faults |
|---|---|
| stopped, with a sentence that names the value | 16 |
| written, the same 54 lines | 24 |
| written, with other lines | 0 |

The 24 are the faults in the refusals: the fixture holds no refusal, and the test of the
oracle tries each of them.

## Right results at the edges

The second writing was given 16,466 inputs at the edges, and each result was given to
the exact checks. A right result that a check refuses is a fault of the check.

| Inputs | Accepted | Refused by the second writing |
|---|---|---|
| scale: every head up to 4,096, and each power of two up to 2^24 with its neighbours | 4,134 | 0 |
| scale: nine heads past 2^24, up to 2^64 - 1 | 9 | 0 |
| scale: the head of 17,236,289 values and 2,000 drawn heads past 2^24 | 2,001 | 0 |
| shares of two tokens: 26 scores at the edges, in pairs, with a query of 1 | 676 | 0 |
| the same with five queries from the smallest float to the largest | 2,657 | 723 |
| shares of 3 to 8 tokens with those scores | 1,500 | 0 |
| scores next to the ends of the exponential | 147 | 0 |
| up to 257 equal tokens; one token over up to 100 others | 71 | 0 |
| shares of drawn rows of mixed sizes, several heads | 600 | 0 |
| attention of two tokens: 16 values at the edges, in pairs, for 8 pairs of scores | 2,042 | 6 |
| attention of 3 to 9 tokens with those values | 1,500 | 0 |
| attention of drawn rows of mixed sizes, several heads | 400 | 0 |

No check stopped on any of the 15,737 results. The 729 refusals are scores or results
that leave the 32-bit range, which the second writing refuses as the crate does.

A first run of this series was stopped by hand after 35 minutes, in its last family,
which had not ended. As read in the code and not measured: with scores thousands apart,
the exact softmax of the first slice works on fractions with very long denominators.
That family was run again with queries and keys of up to 37.5 and ended; the shares of
rows of every size are in the family before it.
The head of 17,236,289 values comes from a separate search, told in the
[implementation record](02-implementation.md#found-by-edge-inputs): the check refused its scale before
the correction.

## The inverse rounded twice

Three one-time searches with a throwaway program, to find a value that tells two
roundings of the inverse of a sum from one:

| Search | Sums or pairs tried | Found |
|---|---|---|
| every sum 1 + p of two exponentials | 444,596,224 | 1, which no 32-bit score gives |
| three tokens, two close scores | 8,589,934,592 | 0 |
| three tokens, the third score between -15 and -17 | 8,589,934,592 | 11 |

The first of the 11 is in the fixture. The crate and the second writing give the same
three words for it, `3f1fa01e`, `3ec0bfbf` and `33c8c1c7`; one rounding would give
`3f1fa01f` for the first.

## Limits of this evidence

- The stated distances hold on the values of the oracle. They are not proved for every
  input.
- The exponentials and the normalization keep the checks of the first slice, which are
  distances and not words: a second writing and an exact check that are wrong by one
  word in the same way are stopped only by the fixture of the first slice, where these
  functions have their own lines.
- The definition is the scalar code of the reference runtime. Its builds add in another
  order with vector code; no value is compared with them here.
- WASM32 is run under Node.js with WASI, not in a browser.
- No model file is read. That these functions, put together, give the logits of the
  pinned model is not shown here: it is the subject of TG-006.
- No speed is measured.
- The searches, the edge inputs and the series of faults are one-time local runs. CI
  repeats none of them; it holds the values and the cases that they produced.

## Review of pull request 18, `3987fc7` to `6993a8d`

The owner's review of `618ab92` named three points, one P2 and two P3. The two faults
were reproduced first, on the tree of that commit.

**Reproduced.**

- The case of the review: one head of one value, a query of 1, five keys of words
  `00000000`, `bf012cb6`, `c17b68f2`, `c1f230d8`, `c1f2373e`, values 1, 0, 0, 0, 0. The
  second writing gives `3f1fa01f`, and the exact check accepts it. The test's writing
  with the mask gives `3f1fa01e` with Python 3.12.16 and `3f1fa01f` with Python 3.9.25.
  The 64-bit sum of the five exponentials is 1.6037541339009918 added one by one and
  1.603754133900992 with the `sum()` of Python 3.12.
- A head of 2^53 + 2^29 + 1 values: the second writing gives the scale `323504f3` with
  both Pythons, and the exact check stops on "scale: 1.053671194739536e-08 is not
  1.0536711059216941e-08". The oracle could not have written that scale in a fixture.

**Tests first.** `3987fc7` holds the two regression tests alone, and `664f898` prints the
version of Python in the test job. [Run 51798497248](https://github.com/jeremienunez/tacosGPU/actions/runs/51798497248) on them failed on both Linux
runners, with Python 3.12.3, at the test of the oracle, on
`assert words(attend_with_a_mask(one_value, [1.0], five, kept, 5)) == [0x3F1FA01F]`.
`lint`, `wasm-check`, `wasm-test` and `minimum-rust` passed there. The test stops at its
first failure, so that run does not show the regression of the rounding. Locally:

| Tree | Python 3.9.25 | Python 3.12.16 |
|---|---|---|
| `3987fc7`, tests alone | fails, the scale of the head of the review | fails, the word under the mask |
| `d03b207`, first correction | fails, the scale of the head of the review | fails, the scale of the head of the review |
| `8c8a40e`, second correction | passes | passes |

**The fixture.** Written again at `8c8a40e` with Python 3.9.25 and with Python 3.12.16:
54 lines both times, with the SHA-256 of the committed file,
`5473aa3e22570793750ff9e9b5bedd0468e607395162232a0cc1a0859406453d`.

**Faults in the corrected code.** One at a time on a copy of `scripts/` and `fixtures/`,
judged by the whole test of the oracle, run with Python 3.9.25 and with Python 3.12.16.

| Fault | Stops the test at | Stops `--check` of the oracle |
|---|---|---|
| the size rounded twice, as before | the regression of the review | no |
| the size cut and not rounded | the regression of the review | no |
| the size rounded up | the scale of 17,236,289 values | yes |
| half way always up | the scale of 17,236,289 values | yes |
| half way always down | the ten heads of `8c37580`, at 2^53 + 3 × 2^29 | no |
| the division in 64-bit floats | the regression of the review | no |
| 25 bits kept | the scale of 17,236,289 values | yes |
| 23 bits kept | the regression of the review | no |
| a step of 2 at least | the exact scales of the heads of 4^k values | yes |
| no step for a small head | the same line, with an error of Python | yes |
| the size not multiplied back | the scale of 16,777,216 values, in the oracle | yes |
| the size not rounded at all | the scale of 17,236,289 values | yes |
| the mask: `sum(powers)` back | Python 3.12: the regression of the review; Python 3.9: the same case under `math.fsum` | no |
| the mask: `math.fsum(powers)` | the regression of the review | no |
| the mask: added from the last | the regression of the review | no |

The 30 runs fail the test. Seven faults of the rounding change the scale of a recorded
head and stop the oracle too; five change no recorded line, and only the tests see
them. One fault in the crate, `head as f64 as f32` in `heads.rs`, on a copy with its own
build folder: `bdd_c01_score_scale` fails, with `323504f3` where `323504f2` is required.

**Sizes of a head up to 64 bits.** 52,289 sizes given to the second writing, then to the
exact check of the scale: 1 to 4096; the 4,097 sizes from 2^24 - 2048 to 2^24 + 2048; for
each count of bits from 25 to 64, 200 drawn sizes, 200 half way between two 32-bit
floats, 200 one over, 200 one under, and 200 that are 32-bit floats; the last 4,096
sizes under 2^64.

| | second writing of `618ab92` | corrected |
|---|---|---|
| accepted | 51,371 | 52,289 |
| refused | 918 | 0 |

The 918 are 458 sizes one over half way and 460 one under, all of 54 to 64 bits. No
drawn size and no size half way is among them: this is why the sweep of the slice,
which drew 2,001 sizes past 16,777,216, did not see it.

**A hidden score that is not finite.** With the largest 32-bit float as query and as
hidden key, in one head of one value: the hidden score is plus infinity, the masked
score is NaN, both shares of the test's writing with the mask are NaN, and the second
writing gives the visible token a share of exactly 1. With a hidden key whose score is
finite, the shares are `3f800000` and 0. The test of the oracle asserts each.

**The positions, looked at and not changed.** 319 even sizes past 2^54 whose two
roundings give another float than one, with three bases and, for each, no extension and
two extensions: 2,871 plans from the second writing of the positions as it is, and with
its sizes rounded once. The 957 plans without an extension have the same words; the
1,914 with an extension differ in the two pairs where the speed changes. In a second
run on 720 plans of such sizes, the exact check of the positions accepts the 240 without
an extension and stops on the 480 with one, on "plan: pairs", the reason recorded in
the review of pull request 16.

**Local run, on the tree of `227831d`.** 29 commands pass, run once, on two cores at
the lowest priority, with rustc 1.95.0 and Node.js 26.15.1: the 23 of the section
"Local results", and the three oracles and their three tests again under Python
3.12.16. Registry, layout and ICM checks, 52 mapped tests and 108 code files; the three
oracles find their fixtures, 137, 268 and 54 lines, under both Pythons, and their tests
pass under both; formatting, and Clippy on both crates checked again; `cargo test`
with 57 tests passed and 2 ignored; the release build and both benchmark smoke runs,
`"equal":true`; both WASM32 targets, with 56 tests passed under Node.js; Rust 1.81.0
with 57. `6993a8d` changes one paragraph of the page; the checks of the registry, the
layout and the ICM passed again on the commit that adds this section.

**CI.** Runs [51802533036](https://github.com/jeremienunez/tacosGPU/actions/runs/51802533036) and [51802952428](https://github.com/jeremienunez/tacosGPU/actions/runs/51802952428) passed on `227831d`, six jobs each. In the
log of the first, with Python 3.12.3 on x86-64 and on native ARM64, the three oracles
find their 137, 268 and 54 lines and the test of the attention oracle passes;
`bdd_c01_score_scale` passes on x86-64, on native ARM64, as `wasm32-wasip1` under
Node.js 22.23.5 and with Rust 1.81.0.

**Limits of this section.** The faults, the sizes and the plans of the positions are
one-time local runs on copies: CI holds the cases that they produced, not the series.
The part of C01 on sizes past 2^53 is compiled on 64-bit machines only: as WASM32 the
largest size is 2^32 - 1, which is a 64-bit float as it is. The page states what the
mask supposes; what the reference runtime gives for a hidden score that is not finite
was not run. The red run shows the first regression; the second is shown locally.

## After the merge of the correction, 2026-12-25

[Pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19) was merged into the feature branch as `9309be4` at 15:08 UTC, on the
owner's word. Its tree is the tree of `bd22a0a`, the head that had been checked. The
validations of pull request 18 were run again on `9309be4`:

| Check | Result |
|---|---|
| "Core correctness", push [51804684598](https://github.com/jeremienunez/tacosGPU/actions/runs/51804684598) and pull request [51804688751](https://github.com/jeremienunez/tacosGPU/actions/runs/51804688751) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)`, Python 3.12.3 | the three oracles match on both, 137, 268 and 54 lines, with the same largest distances; the test of the attention oracle passes; C01 to C06 pass |
| `wasm-test`, `minimum-rust` | C01 to C06 pass as `wasm32-wasip1` under Node.js 22.23.5 and with Rust 1.81.0 |
| `lint`, `wasm-check` | passed |
| local, one run at low priority on the owner's VM: the 29 commands of the section "Review of pull request 18" | all passed; the three oracles find their fixtures under Python 3.9.25 and 3.12.16; 57 tests on x86-64 and with Rust 1.81.0, 56 as WASM32; the smoke runs print `"equal":true` |

The owner merged the feature into `main` as `9c958b6` at 15:27 UTC. The tree of `main`
is the tree of `9309be4`, and "Core correctness" passed on it with its six jobs:
[run 51807071939](https://github.com/jeremienunez/tacosGPU/actions/runs/51807071939).
