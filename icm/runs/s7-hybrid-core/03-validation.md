# TG-013 · Validation: what ran, where, and what stays open

Run on 30 December 2026 on `feature/tg-013-hybrid-engine`, rebased that day on `main`
at `bc3056c`. Nothing is pushed: no hosted runner saw this revision. The tree checked
is the one of the commit `test(hybrid): hold each block of the real 2B file alone to
recorded values`; the commit after it changes pages and the comment at the head of one
record. Every check below passed. The [gate](03-validation.check.md) passes with what
[stays open](#what-stays-open). The branch was pushed afterwards, and its review asked
for corrections: [the review of pull request 68](#review-of-pull-request-68) holds what
failed, what was corrected and what ran again.

## Machines

| Machine | Role | Toolchain |
| --- | --- | --- |
| Laptop, Linux x86-64, Intel Core Ultra 9 275HX, 24 threads | baseline, real files | rustc 1.100.1, Node 24.15.0, Python 3.14.4 |
| OnePlus CPH2747, ARM64, 8 threads | native ARM64 tests | static `aarch64-unknown-linux-musl` programs built on the laptop with rustc 1.93.1 and run through `adb shell` |
| Node WASI runner on the laptop | 32-bit `usize` | `wasm32-wasip1` |

## Baseline on x86-64

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/check_bdd.py && python3 scripts/check_layout.py && python3 scripts/check_literals.py
python3 scripts/check_icm.py && python3 scripts/check_oracle.py
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/hybrid_memory.py --contexts 512,1024,2048,4096,8192 --check fixtures/hybrid/memory.tsv
python3 scripts/tests/test_hybrid_reference.py
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
node scripts/web_size.mjs && node web/tests/module.mjs
```

Every command exits 0, after the rebase. The registry maps 191 Rust tests and keeps 45
future scenarios, 33 of them the page's, which came with `main`. The workspace runs 193
tests and ignores 30 that need a file; the 32-bit run of the core passes 162 tests and
ignores 14. On 32 bits the 27B file cannot be addressed: its directory is refused with
`SizeOverflow`, which `bdd_m13_hybrid_ledger` and `bdd_h03_configuration` both hold.

**The rebase.** The 37 commits of the branch were replayed on the 51 that `main` gained.
Three conflicts, in [active.md](../../active.md) and the
[changelog](../../../CHANGELOG.md): both sides are kept. In the crates, the scenarios,
the fixtures and the scripts, the rebase brought only the files of `main`: one test of
`tacosgpu-web`, two scenario files of the page and a script of the page.

## The 1.7B file

| Check | Result |
| --- | --- |
| `bdd_l15_dense_unchanged`, x86-64, before and after the rebase | the 39 commands recorded from the [program of before](../../../fixtures/hybrid/README.md#the-records-of-the-command-line) give the same exit codes, outputs and diagnostics; the eight renamed first lines are all met |
| The same on the phone | the program of before and the program under test, both built for ARM64: the record is written there by the first and played by the second; 39 commands the same, the four-row kernel and its threads included |
| Phone record against laptop record | 37 commands the same byte for byte; the other two are the memory plan, which takes four threads by itself on ARM64, as before |
| `every_decision_matches_the_pinned_four_thread_replay` | passes on x86-64 and on the phone |
| `bdd_l03_plain`, `bdd_l04_chat`, `bdd_l05_context`, `bdd_m11_admission`, `bdd_m12_session_allocations`, `invalid_stdin_with_a_verified_model` | pass on x86-64 |
| `model_memory`, `model_configuration`, `model_weights`, `model_tokenizer` of the core, with the file | pass on the phone; the first two also on x86-64 |

## The hybrid files through the program

Reference: PrismML llama.cpp `b12397`, CUDA, as the
[fourth part](02-implementation.md#fourth-part-a-session-and-the-real-files) records
it. Each run gives the prompt as 23 token IDs and traces the chosen tokens.

| File | Tokens asked | Same as the reference | Stop | Text |
| --- | ---: | --- | --- | --- |
| 2B | 8 | 8 of 8 | `Limit` | the first words of the reference's |
| 2B | 48 | 48 of 48 | `Limit` | the first words of the reference's |
| 2B | 64 | 58 of 58: the reference ends its text there | `Eos` | the whole text of the reference |
| 4B | 8, then 48 | 8 of 8, 48 of 48 | `Limit` | the first words of the reference's |
| 9B | 8, then 48 | 8 of 8, 48 of 48 | `Limit` | the first words of the reference's |
| 27B | 8 | 8 of 8 | `Limit` | the first words of the reference's |
| 27B | 48 | 24 of 24: at step 24 the two part on a near tie, which the fourth part classed | `Limit` | not compared past that step |

The plan of each file is accepted at each offered context, from 512 to 8192. On four
threads it asks for 475,204,503 bytes (2B), 1,049,749,743 (4B), 2,098,403,343 (9B) and
6,233,695,015 (27B) at 512, and for 692,503,575, 1,581,621,487, 2,630,258,959 and
7,268,866,855 at 8192. With the 2B file, one thread gives the tokens and the text of
four, on the laptop and on the phone.

Durations with eight tokens, reading and hashing the file included: 12 s (2B), 30 s
(4B), 56 s (9B) and 186 s (27B) on the laptop, 35 s (2B) on the phone. **They are not
speed measurements.**

## Each block of the 2B file alone

Scenario h35, with the record that
[HYBRID.md](../../../docs/HYBRID.md#what-was-measured) describes: the state after each
of the 24 layers, by the NumPy program of the framing, run unchanged on the pinned file
for the prompt of 23 tokens.

```sh
TACOSGPU_HYBRID_MODELS=<the folder of the files> TACOSGPU_HYBRID_WITNESS=<the record> \
  cargo test --release -p tacosgpu-core --test hybrid_real -- --ignored --nocapture bdd_h35
```

| Blocks | How many | `float`: largest gap | Bound |
| --- | ---: | --- | --- |
| recurrent | 18 | 8.3e-6, block 9 | 1e-4 |
| attention | 6 | 2.6e-6, block 3 | 1e-4 |

The test passes. It fails on a copy of the record where the state of block 3 is the one
of block 7, naming block 3 and its operator, and on a copy where one block is missing.
With the same record the walk of `bdd_h30_real_files` holds the 24 states in order:
8.8e-6 at most, and no gap from the lookup to the scores.

## Native ARM64

59 test programs of `tacosgpu-core` and `tacosgpu-cli` were run on the phone. 58 end
with exit code 0: 176 tests pass and 23 are ignored for a file. The 59th,
[command.rs](../../../crates/tacosgpu-cli/tests/command.rs), fails three tests of four
because it starts the program at the path of the laptop. The replay of the 39 commands
covers the same refusals of arguments on the phone. These programs were built before
the rebase and before h35: neither changed a file of the two crates outside the test
of the real files and its support.

## Review of pull request 68

The branch was pushed as [#68](https://github.com/jeremienunez/tacosGPU/pull/68) at `1fd8c36`, where the hosted runners passed
their 27 checks. The review of that revision asked for nine corrections before the
merge. Each was reproduced on `1fd8c36` first, then corrected on
`correction/tg-013-hybrid-engine/pr-68`: the tests that fail, then the corrections, one
commit each. The tree checked is the one of `3d9bebf`; the commit after it changes
records only.

| Finding | On `1fd8c36` | On the correction |
| --- | --- | --- |
| P1 · the plan reads before it looks at the budget (`hybrid/open.rs`) | 16,777,216 bytes of the 2B file read with a budget of one byte, 5,778,208 of them tensors | `strace` on the 2B file: no open with a budget of one byte, exit 1 with the bound 429,183,457; one read of 10,999,008 bytes without a budget. l16, and `pinned_directories` on the four files |
| P2 · the plan takes an `int8` group that cannot run (`hybrid/mod.rs`) | exit 0 on the four files; a generation read the 429,183,456 bytes of the 2B file and stdin before it refused | exit 1 on the four files, no plan printed; a generation reads the directory alone (`strace`) and refuses, also with an empty input. l17 |
| P2 · helpers that do not all start get more rows than they hold (`engine/ternary.rs`) | 12 rows, 4 threads asked, 1 helper started: `InvalidShape`; on the 2B file, `generation failed` | the engine tests pass at 2 to 6 threads asked and every count of helpers started; on the 2B file, 0, 1 and 2 helpers of 3 give the six tokens of the reference and the line `setting threads started <n>` |
| P1 · a campaign takes the session of another text (`campaign.py`, e19) | same fingerprint for two texts at one path | the identifiers of the prompt are in the fingerprint; each campaign reads its text again |
| P2 · token times not held to the tokens (`table.py`, e17) | a rate from fewer times than tokens, from texts, from negative times | refused as unreadable output |
| P2 · a rate for one token (`table.py`, e15) | the engine's own rate was taken | no rate |
| P2 · one lock per output directory (`engines/leftovers.py`, e20) | two benches on one phone with two outputs | one lock per device, in the temporary directory of the machine |
| P2 · the browser in front asked of every engine (`thermal.py`, e12) | every pass of a native engine discarded | asked only of an engine that runs in the browser; the screen and the charge of all |
| P2 · the time of a series judged once (`run.py`, e13) | 63 s for a maximum of 20 s, series `complete` | each pass spends its time; a pass that reaches the maximum is stopped, the series `abandoned` |

The six bench cases are those of the reviewer's script: 6 failures on `1fd8c36`, 6 pass
on the correction. The reviewer's test of the partial start runs under its name,
`review_partial_helper_start`.

One defect came with the first correction and left with the last commit: a budget under
the file was refused before the settings that the machine alone bounds, so more threads
than the machine has, with a budget of one byte, left with 1 where the command is
invalid. A test holds the order: the bounds of the machine first, as for the 1.7B file.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
RUSTUP_TOOLCHAIN=1.81.0 cargo test --workspace --locked --offline
cargo test --locked --offline -p tacosgpu-core --features tiny-character-table
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
python3 scripts/check_bdd.py && python3 scripts/check_layout.py && python3 scripts/check_literals.py
python3 scripts/check_icm.py && python3 scripts/check_oracle.py
python3 scripts/hybrid_records.py --check fixtures/hybrid
research/hybrid/check.sh
scripts/build_web.sh && node web/tests/module.mjs && node scripts/web_size.mjs
```

Every command exits 0 on the laptop. The registry maps 193 Rust tests, two more: l16
and l17. The workspace runs 199 tests and ignores 31 that need a file, with rustc
1.100.1 and with 1.81.0; the 32-bit run of the core passes 162 tests and ignores 14,
and the two test files of `tacosgpu-web` pass there. The bench passes its 26 scenarios:
six were extended, none was added.

With the real files, on `841533b`, two commits before the tree checked, which changed
only the order of two refusals: the 1.7B file gives the 39 recorded commands of before
(`bdd_l15_dense_unchanged`), and `bdd_l03_plain`, `bdd_l04_chat`, `bdd_l05_context`,
`bdd_m11_admission`, `bdd_m12_session_allocations`, `invalid_stdin_with_a_verified_model`
and the four-thread replay pass; the 2B, 4B, 9B and 27B files give 8 of 8 tokens of the
reference through the program, and the 2B file the same words on one thread.
`pinned_directories` ran again on `3d9bebf`, on the four files.

What this correction does not establish:

- **The hosted runners are not in this record.** The checks above ran on the laptop;
  those of the hosted runners are on the pull request of the correction.
- **No test of the command forces a partial start.** The engine tests force it on the
  function that the command calls. On the 2B file it was forced by hand, with a
  preloaded library that refuses the start of a thread: evidence, not a test.
- **The phone did not run it.** Nothing ran on ARM64 after the correction.
- **A session of the bench recorded before the correction is measured again**: its
  fingerprint does not hold the identifiers of its prompt.
- **The front page is not changed.** The review also asks that its list of files tell
  the four new files from the 1.7B file of the browser and from the lab: that page is
  outside the files of this correction, and waits for the owner.

## Scenarios

n01 to n04, m13, l07 to l14, l16 and l17 run in the baseline, on x86-64 and, for
the core, on 32 bits; all but l16 and l17 also ran on the phone. l15, h30, h35 and the tests of the pinned files run on request,
with the variables that the head of each test lists. d12 to d15 ran with the
[tokenizer](../../../docs/TOKENIZER.md#the-cut-of-the-hybrid-files) of this run and
stay in the baseline.

## What stays open

- **H01 stays planned in the roadmap: counting it is the owner's decision.** What the
  [scope](01-scope.md) asks of this run on the real 2B file is met: the lookup, each
  block, the last normalization, the scores and the greedy tokens meet the recorded
  values. The attention is compared apart, block by block. Inside a recurrent block of
  a real file, the convolution and the recurrent state are not recorded apart: they are
  compared stage by stage on the small models.
- **The 4B, 9B and 27B files have no recorded values**: they are held to the choices of
  the reference runtime.
- **One choice of the 2B file under `int8/32` is still to explain**, step 22, as the
  fourth part says. Under `float`, the default, the program follows the reference.
- **The tests of h25 to h31 and of l07 to l14 came after the code that they hold.**
  h32 to h35 are not in the catalogue of the plan and wait for the owner's reading.
- **x11 stays planned**: no conversation with a hybrid file.
- **This record holds no hosted run of the correction of the review.** The hosted
  runners passed `1fd8c36`, as [#68](https://github.com/jeremienunez/tacosGPU/pull/68).
  The ARM64 programs were built with rustc 1.93.1, not 1.100.1: the Android and musl targets of
  the laptop belong to that toolchain.
- **Nothing here is a speed**, and no GPU path computes this graph.
