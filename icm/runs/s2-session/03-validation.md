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
