# TG-005 validation — the tokens of a text through every block

Tested revision, 2026-12-26, branch `feature/tg-005-session`: `abd6c8a`, the last commit
that changes code, tests, workflows or pages. The last commit that changes Rust code or
a Rust test is `49f798e`. On GitHub runners and on one local machine. The records of the
run were committed after it and change none of these.

## CI on native runners

`Core correctness` passed for `abd6c8a` with rustc 1.100.1 and Python 3.12.3:
[run 52021468471](https://github.com/jeremienunez/tacosGPU/actions/runs/52021468471) on the push and [run 52021588032](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588032) on pull request 27 (#27), six jobs
each. It was the first run of the CI on this branch.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | `model_session.py --check`: 27 lines identical, in 19 seconds. Its test passes: the record written again byte for byte; 7 counts of a cache as the plan and the figures give them and 4 contexts refused; the first token of the first text has the words of the record of the block; 6 sets of results that are not told apart refused; 6 texts or steps give no record; 29 altered records refused. The test of `session_reference.py` passes on files written there: 25 files refused, 5 with two high scores exactly 1/1024 apart taken, 19 altered records refused; it says that the committed record was not built again, since this workflow does not fetch the files of BitGPU. The lists of paths hold: 37 paths, 9 scripts and 7 Rust tests for the real-model workflow, 77 altered workflows refused. `cargo test --workspace`: 89 passed, 8 ignored; the core with the tiny table: 86 passed, 8 ignored |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps, lines and counts |
| `wasm-test` | the tests of the core as `wasm32-wasip1` under Node.js 22.23.5: 86 passed, 8 ignored, with the standard table and again with the tiny one |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown`, with each table |
| `lint` | `cargo fmt --all --check`, then Clippy 1.100 on every target with warnings as errors, with each table |
| `minimum-rust` | the workspace tests with rustc 1.81.0, 89 passed and 8 ignored; the core with the tiny table, 86 passed and 8 ignored |

The eight tests ignored are the seven scenarios on the real file, S08 among them, and
D11. S02 to S07 are among those that pass, by name, in each of these runs: on x86-64, on
ARM64, as WASM32 and with Rust 1.81, with each table. The scripts of the earlier slices
find their records again in the same jobs: the memory figures, the configuration, the
weights of the small model and its block.

`Real model import` passed for `abd6c8a` on x86-64 and on native ARM64, with rustc
1.100.1 and Python 3.12.16: [run 52021588039](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588039). On each runner, after the steps of the earlier
slices, which pass (G01, M08, R05, V04, B07, D08 with each table, each failing first
without the file):

| Step | Result |
|---|---|
| the four files of BitGPU fetched at the pinned revision | `logits.bin` with a ceiling of 7,280,112 bytes, its exact length |
| `session_reference.py --check` on the fetched files | 16 lines identical: the committed record is the one that the files of BitGPU give |
| the test of that script, with the folder of the fetched files | passes, and builds the committed record again from them |
| S08 without the model file | fails: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| S08 on the whole pinned file | passes, in 14.72 seconds on x86-64 and 23.20 on ARM64 |

`Reference runtime` did not start: this branch changes none of the paths of its two
lists, and nothing of the tokenizer or of the reference run.

## S08 on three machines

S08 prints its largest distances. The four figures are the same, to the last digit
printed, in the local run and on both runners:

| Machine | Largest distance of a score | Of a size | The last token alone: a score | A size | Time of the test |
|---|---|---|---|---|---|
| local, x86-64, one core at the lowest priority | 2.861023e-5 | 4.8828125e-4 | 2.6023424e1 | 8.571728e2 | 125.43 s |
| runner x86-64 | 2.861023e-5 | 4.8828125e-4 | 2.6023424e1 | 8.571728e2 | 14.72 s |
| runner ARM64 | 2.861023e-5 | 4.8828125e-4 | 2.6023424e1 | 8.571728e2 | 23.20 s |

The test requires less than 2.0e-4 for a score and less than 2.0e-3 for a size, and more
than a thousand times these for the last token alone. The scores compared are as large
as 24, and the sizes are between 667 and 1,521. Equal largest distances do not show that
every score is the same word on both architectures: S08 compares within a distance.

The times are those of one run each, 13 tokens and their scores, on shared machines: an
order of magnitude. About 1.1 seconds for a token on the x86-64 runner, 1.8 on the ARM64
runner, 10 on one core of the local machine at the lowest priority. No test holds a
speed.

## Local environment

One shared virtual machine, x86-64, eight threads of a Xeon Platinum 8167M at 2.0 GHz,
Linux 6.12. rustc 1.95.0 and 1.81.0, Clippy 1.95.0 and 1.100.1, Node.js 26.15.1, Python
3.9.25 and 3.12.16. The pinned model file, 248,302,272 bytes; the files of BitGPU at the
pinned revision `fb2d6c00a9a6800a1d92722b87af03007c59ab10`. The commands and the series
of faults ran on two cores at the lowest priority.

## Local results

One run of 35 commands on the tree of `25e7f7e`. Each ended as it must.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passes |
| Clippy on every target, warnings as errors; the same with the feature `tiny-character-table` | pass, with Clippy 1.95.0 and with Clippy 1.100.1 |
| `cargo test --workspace` | 89 passed, 8 ignored |
| the tests of the core with the tiny table | 86 passed, 8 ignored |
| the workspace tests with Rust 1.81.0; the core with the tiny table | 89 passed, 8 ignored; 86 passed, 8 ignored |
| the core checked for `wasm32-unknown-unknown`, with each table | passes |
| the tests of the core as `wasm32-wasip1` under Node.js, with each table | 86 passed, 8 ignored, twice |
| the release build | passes |
| S08 without the model file | fails, as it must, with the name of the variable to set |

Ten script commands, under Python 3.9.25 and again under Python 3.12.16, each with the
same output:

| Command | Result under both |
|---|---|
| `check_bdd.py` | 86 mapped Rust tests, 12 future scenarios, 98 in all |
| `check_oracle.py`, `check_icm.py`, `check_layout.py`, `test_layout.py` | pass; 162 code files within 200 lines |
| `test_workflow_paths.py` | the real-model workflow: two lists of 37 paths, 9 scripts and 7 Rust tests, 77 altered workflows refused; the reference one: two lists of 15 paths, 35 altered workflows refused |
| `model_session.py --check` | 27 lines identical, in 141 and 98 seconds |
| `session_reference.py --check`, on the files of BitGPU | 16 lines identical |
| `test_session_reference.py`, with the folder of the files of BitGPU | passes; the committed record built again from them |
| `test_model_session.py` | passes, in 172 and 119 seconds |

S08 ran once on the real file, before the commits of the code and of the tests: the
first line of the table of [S08 on three machines](#s08-on-three-machines). It was not
run again locally: both runners ran it on `abd6c8a` and print the same figures.

`abd6c8a` came after that run. It changes one script, its test and three pages: see
[the control with no edge](#the-control-with-no-edge). After it, under both Python
versions: `session_reference.py --check` on the files of BitGPU, 16 lines identical; its
test with the folder of these files, which passes; then `check_icm.py`,
`check_layout.py` and `git diff --check`. Nothing else was run again locally: the Rust
sources, the other script and the workflows are those of the run of 35 commands, and the
CI ran everything on `abd6c8a`.

## Where the expected values come from

No expected value of a test was written by the engine.

| Value | Written by | Held against |
|---|---|---|
| the state, the key and the value of each token in each block of the small model, and its five scores | `model_session.py`, which chains the Python second writing of a block: no code of the crate, each step through its exact check | the record of the block: the first token of the first text, at position 0, has the same words in both records. The script refuses a record where two states or two keys are equal |
| the count of the values of a cache | the same script, from the figures of the model, and the memory plan | each other, and exact arithmetic where a count passes what the machine holds (S03) |
| the scores of the pinned model after its 28 blocks | BitGPU, at a pinned revision: `session_reference.py` reads two of its files, each held to its length and its SHA-256 | the files again, in the workflow of the real model, on both runners |
| the bytes of the rows of a text at context 512 | written as figures in the test, counted by hand from the sizes of the pinned model | `cache_len`, `block_working_len` and the lengths of the configuration of the pinned model, built from its record (S03) |

The Python second writing holds the normalization and the gated activation within their
stated distance, not to the word, as for a block. The refusals of a token are held by
Rust tests alone.

## Deliberate faults in the Rust code

Each fault is one change of the source, made on a throwaway copy with its own build
folder; the six tests of S02 to S07 are run, and the scenarios that fail are noted. The
copy without a fault passes the six. **44 faults, each caught.** The Rust sources and
their tests did not change after the series.

| Part | Faults | Caught by | Of which by one scenario alone |
|---|---|---|---|
| `cache_len` | 1 | S03, S04, S05, S07 | |
| `KvCache::new` | 7 | S02 to S07 | S03: 4 |
| `keys` and `values` | 4 | S02 to S06 | S03: 2 |
| the two sizes that a cache knows of its model | 2 | S05 | S05: 2 |
| the rows given to a block, the tokens held | 8 | S02, S04 to S07 | |
| `advance`: the lengths | 8 | S02, S04 to S07 | S04: 2, S05: 2 |
| `advance`: the full cache and the order of the refusals | 6 | S02, S04 to S07 | S04: 2 |
| `advance`: the chain of the blocks | 8 | S02, S04 to S07 | S05: 1 |

Fifteen faults are caught by one scenario alone: six by S03, five by S05, four by S04.

Five faults of the list are ones that the tests, as first written, would have let
through. That was seen by reading the tests while the list was made, before any series
ran; the tests gained their cases then, and no series ran on the tests as first
written:

| Fault | What it showed | Now |
|---|---|---|
| the working row of the context is asked, always: 1 fault | every test lent the working row of the context | S02 lends the row of the tokens held and one more, at each token: caught by S02 and S04 |
| a state of any length, or a longer one, is taken: 2 faults | before a cache that is not full, the lookup of the token refuses such a state with the same refusal | S04 gives a state one value short and one value long to a full cache: each caught by S04 alone |
| the blocks, or the keys, are not compared: 2 faults | the cache of the pinned model differs from the small one by both sizes at once | S05 cuts two caches one size apart, each in a row of a length that the small model accepts: each caught by S05 alone |

No fault was put in the three refusals that no test reaches: see the limits.

## Deliberate faults in the scripts

A tool reads each script and makes one fault for each control — a call of `require`, or
an `if` that stops: the control removed; each part of an `and` made true alone; each
part of an `or` made false alone; `<` exchanged with `<=`, `>` with `>=`; `==` with
`!=` in a control of one comparison. It deletes the compiled files before each run and
asks Python to write none. Both series ran under Python 3.12.16.

First series, on the scripts of `25e7f7e`: **32 faults, 31 caught by the test of their
script, 1 passed.**

| Script | Faults | Caught |
|---|---|---|
| `model_session.py` | 18 | 18 |
| `session_reference.py` | 14 | 13 |

### The control with no edge

The fault that passed made a `>=` a `>` in `session_reference.py`: two neighbours among
the six highest scores of a token had to be at least 0.001 apart. The scores are 32-bit
numbers, and no two of them differ by exactly the 64-bit number 0.001: the two controls
refuse the same files. The fault changed nothing.

Rather than leave a control whose edge no value reaches, `abd6c8a` makes the smallest
gap 1/1024, a power of two. The test of the script now holds the edge for each of the
five pairs of neighbours: two scores exactly 1/1024 apart are taken, and the lines
written are the expected ones; one 32-bit step closer, or equal, is refused. The
committed record did not change: the closest two high scores of BitGPU are 0.0025
apart, and S08 takes each score within 0.0002, less than a quarter of the gap.

Second series, on the script of `abd6c8a`: **the 14 faults of `session_reference.py`,
each caught**; the fault that had passed fails on the pair that is exactly 1/1024
apart. `model_session.py` and its test did not change after the first series.

The tool makes no fault in what a script computes outside a control. What
`model_session.py` computes is held by the Rust tests that read its record, and by the
record of the block for its first token.

## Limits of this evidence

- **Numbers of tokens, not a text.** Nothing here writes a conversation with the
  template of the model, joins the parts of a text, or chooses a token. S01 stays
  planned.
- **One text of 12 tokens on the real file, from one other engine.** S08 holds 154
  scores of each token, the order of the five highest and the size of each row, within a
  distance. It says nothing of the distance to llama.cpp, which is TG-006, nor of a text
  longer than 12 tokens: the cache of context 512 is never full on the real file.
- **A full cache is held on the small model alone**, with contexts of 1, 3 and 4 tokens.
- **Three refusals are reached by no test**, because no file gives what reaches them:
  `SizeOverflow` from `KvCache::new`; `SizeOverflow` and `InvalidShape` from `advance`.
  No fault was put in them.
- **The faults are those that I thought of**, in the Rust code, and those that one tool
  makes in the controls of the scripts. The series of the Rust code ran on the tree of
  `25e7f7e`; the Rust sources did not change after it.
- **The record of S08 depends on the repository of another project.** If it goes, the
  step that rebuilds the record fails, and the committed record stays.
- **The bytes of the rows of a text are counts**, held against the configuration. No
  program was measured, on any device.
- **No speed is held by a test.** The times above are one run each on shared machines.
- **The implementation gate was written before `abd6c8a`**: it gives 127 lines for
  `session_reference.py`, which has 129 since.
- **Clippy**: the version of the CI is installed beside the local one; nothing pins it,
  and a newer one may ask for more.

## Review of pull request 27, `447316b` to `ca2bf60`

The owner reviewed [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) at `e0be4d8`: one fault of the second
priority, in the length of the row of a cache, and two optional remarks of the third.
The correction is on `correction/tg-005-session/pr-27`, cut from the feature branch at
that commit and proposed as [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into the feature branch.

The fault is in the Rust core: what the changes touch ran more widely than for remarks
of the third priority, once. The 35 local commands and the series of deliberate faults
above were not run again, S08 was not run locally, and the tests alone were not pushed
apart to see them fail on the runners: their failures are local.

### Before the correction

On `e0be4d8`:

- where a count is 32 bits, `cache_len` gives a length for the pinned model up to a
  context of 18,724 tokens, 4,294,836,224 bytes. A row is at most `isize::MAX` bytes
  long, 2,147,483,647 there: the 9,362 contexts from 9,363 to 18,724 have a length and
  no row. S03 held the limit of the count, not the one of a row;
- `advance` takes a token in a cache of four tokens, with weights trained for two;
- the two lists of the workflow of the real model hold neither
  `scripts/operator_float32.py` nor `scripts/operator_oracle.py`, which the scripts of
  the two records of BitGPU import themselves.

The tests of `447316b` and `964cdc2`, before any correction, with Rust 1.95.0:

| Test | Answer |
|---|---|
| S03 as `wasm32-wasip1` under Node.js | fails at the context 9,363: `left: Ok(536911872)`, `right: Err(SizeOverflow)` |
| S03 natively, on x86-64 | passes: on 64 bits no context of the two models reaches the limit |
| S05 natively | fails: `a cache of four tokens`, `left: Ok(())`, `right: Err(InvalidLength)` |
| `test_workflow_paths.py`, Python 3.9.25 and 3.12.16 | 4 problems: each of the two modules is in the paths of neither event |

### After the correction

On the tree of `b5a43de`, on two cores at the lowest priority, once:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| Clippy with `-D warnings`, 1.95.0 and 1.100.1, with each table of the classes | clean |
| `cargo test --workspace --locked --offline`, Rust 1.95.0 | 89 passed, 8 ignored |
| the same with Rust 1.81.0 | 89 passed, 8 ignored |
| the core with the tiny table, Rust 1.95.0 and 1.81.0 | 86 passed, 8 ignored |
| `cargo check` of the core for `wasm32-unknown-unknown` | clean |
| the core as `wasm32-wasip1` under Node.js 26.15.1, with each table | 86 passed, 8 ignored |
| `check_bdd.py`, `check_icm.py`, `check_layout.py`, Python 3.9.25 and 3.12.16 | pass: 86 mapped tests, 12 planned; 162 code files within 200 lines |
| `test_workflow_paths.py`, both Pythons | 39 paths in each list, 83 altered workflows refused |
| `model_session.py --check`, both Pythons | 27 lines identical; 141 s and 97 s |
| `test_model_session.py`, both Pythons | passes: 29 altered records refused; 171 s and 119 s |

`ca2bf60` then changes one comment of the core. On it: the format, Clippy of both
versions on every target, and the tests of the session and of the memory plan.

Not run locally: S08 on the pinned file, and the other script checks of the core
workflow. Both are left to the runners.

Faults, each made once and alone in a copy of the tree with its own build folder, by a
program that is not in the repository; the tests of the session ran natively and as
WASM32 for each:

| Fault | Native | WASM32 |
|---|---|---|
| in `cache_len`: the control removed | green | S03 fails |
| the bytes held against `usize::MAX` | green | S03 fails |
| the values held against `isize::MAX`, not the bytes | green | S03 fails |
| another refusal than `SizeOverflow` | green | S03 fails |
| half the limit | green | S03 fails |
| the last context that has a row, 9,362, refused | green | S03 fails |
| the first context without a row, 9,363, taken | green | S03 fails |
| in `advance`: the control of the context removed | S05 fails | S05 fails |
| the trained context itself refused | S05 fails | S05 fails |
| the tokens held compared, not the context | S05 fails | S05 fails |
| one token more than trained taken | S05 fails | S05 fails |
| looked for after the full cache | S05 fails | S05 fails |
| looked for after the token | S05 fails | S05 fails |
| said as a full cache | S05 fails | S05 fails |

14 faults, each caught. Not in the list: `>=` for `>` against `isize::MAX`. It changes
nothing by construction, because the bytes of a cache are a multiple of four and that
limit is odd.

### On the runners

[52026948801](https://github.com/jeremienunez/tacosGPU/actions/runs/52026948801) and [52026973571](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973571) passed on `ca2bf60` with their six jobs: S02
to S07, with the new cases of S03 and S05, on x86-64, on native ARM64, as WASM32 under
Node.js and with Rust 1.81, with each table of the classes of characters. Each job
prints 175 tests passed and 16 ignored for the two tables, the WASM32 one 172 and 16;
S03 and S05 are printed `ok` twice in each. The cases of S03 where a count is 32 bits
ran in the `wasm-test` job. The test of the paths passes on both Linux runners: 39
paths in each list, 83 altered workflows refused.

[52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564), the workflow of the real model, ran because the pull request changes its
own file and the folder of the cache. On native ARM64 it passed at once. On x86-64 the
step that fetches the files of BitGPU failed at the first attempt: the server that
holds them answered 503 to the request for the first file and to its three retries, in
seven seconds, while the ARM64 job was passing the same step. The job was run again
once and passed. On both runners the two records of BitGPU are rebuilt line for line,
17 and 16 lines, and S08 fails without the file and passes with it, in 14.74 s on
x86-64 and 24.10 s on ARM64, with the largest distances of before, digit for digit:
2.861023e-5 for a score and 4.8828125e-4 for a size. G01, M08, R05, V04, B07 and D08
pass there too.

The commit of the records after `ca2bf60` changes no code, test, workflow or fixture:
the records of this run, the TODO, the changelog and the BDD matrix. It carries
`[skip ci]`: the checks ran on the tree that it leaves unchanged.

### Limits of this correction

- **The control of the row is held as WASM32 alone.** On a 64-bit machine no context of
  the small model or of the pinned one comes near `isize::MAX` bytes: the seven faults
  in it pass every native run. One job of the core workflow, `wasm-test`, holds it.
- **The cache against the trained context is held on the small model**, said to be
  trained for two tokens by a file made for the test.
- **Nothing of the 44 faults in the Rust code and of the 32 in the scripts was run
  again.** The faults above are those of the lines that the correction adds.
- **Three other lengths, in slices that are merged, are held against `usize` alone**,
  as `cache_len` was: `block_working_len`, `Tokenizer::working_len` and
  `Q1Matrix::byte_len`. B05 and D07 hold that limit as the largest length given. On 32
  bits the working row of a block has no row from 536,848,128 visible tokens on, and the
  one of a text from a piece of 76,695,845 bytes on: no file known comes near. They are
  not changed here, and are left to the owner.
- **18 files are still in neither list of the workflow of the real model**: 16 Python
  modules that its scripts import in chain, and two support files that its Rust tests
  take in, `tests/support/operator_fixture.rs` and `tests/support/position_fixture.rs`.

## After the merge of the correction, 2026-12-27

[Pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) was merged into the feature branch as `c5b47c3` at 06:26 UTC, on the
owner's word. Its tree is the tree of `c3e98e2`, the head of the correction. The checks
of pull request 27 started by themselves on `c5b47c3` and were read there:

| Check | Result |
|---|---|
| "Core correctness", push [52068740912](https://github.com/jeremienunez/tacosGPU/actions/runs/52068740912) and pull request [52068743700](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743700) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)` | 175 tests pass on each for the two tables, 16 ignored; S03 and S05 are printed `ok` with each table; the test of the paths passes, 39 paths in each list |
| `wasm-test`, `minimum-rust` | 172 tests pass as `wasm32-wasip1` under Node.js and 175 with Rust 1.81.0, S03 and S05 among them with each table |
| `lint`, `wasm-check` | passed |
| "Real model import", [52068743722](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743722) | S08, D08, B07, V04, R05, M08 and G01 pass on the real file on x86-64 and on native ARM64, each after failing when asked to run without it; S08 at the same largest distances, 2.861023e-5 for a score and 4.8828125e-4 for a size; the step that fetches the files of BitGPU passed at once on both |

Nothing was run again locally after this merge: the tree is the one that was checked
before it.

[Pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) was merged into `main` as `b84bf96` at 06:32 UTC, on the owner's
word. The tree of `main` is the tree of `c5b47c3`. "Core correctness" passed on it with
its six jobs, [52069339470](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339470), with the same counts of tests, and "Real model
import" on both architectures, [52069339456](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339456), with the same distances for S08.
