# TG-005 validation — the tokenizer

Tested revision, 2026-12-26, branch `feature/tg-005-tokenizer`: `8410d36`. The last
commit that changes code is `61ad01a`; `8410d36` changes a page and a record. On GitHub
runners and on one local machine. The records of the run were committed after it and
change none of these.

## CI on native runners

`Core correctness` passed for `8410d36` with rustc 1.100.1 and Python 3.12.3:
[run 52007046815](https://github.com/jeremienunez/tacosGPU/actions/runs/52007046815) on the push and [run 52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070) on pull request 26 (#26), six jobs
each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the two tables are found again from the record of the classes, 8,328 and 4,473 bytes; the tests of the four scripts pass, with 38, 30, 68 and 47 cases refused; the lists of paths of the two workflows hold, 67 and 35 altered workflows refused; `cargo test --workspace`: 83 passed, 7 ignored; the core with the tiny table: 80 passed, 7 ignored; `pieces` runs with each table |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts |
| `wasm-test` | the tests of the core as `wasm32-wasip1` under Node.js 22.23.5: 80 passed, 7 ignored, with the standard table and again with the tiny one; `pieces` runs as WASM with each table |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown`, with each table |
| `lint` | `cargo fmt --all --check`, then Clippy 1.100 on every target with warnings as errors, with each table |
| `minimum-rust` | the workspace tests with rustc 1.81.0, 83 passed and 7 ignored; the core with the tiny table, 80 passed and 7 ignored |

The seven tests ignored are the six scenarios on the real file and D11. D01 to D07, D09
and D10 are among those that pass, in each of these runs.

`Real model import` passed for `8410d36` on x86-64 and on native ARM64:
[run 52007053120](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053120). On each runner, after the steps of the earlier slices:

| Step | Result |
|---|---|
| D08 without the model file | fails: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| D08 on the whole pinned file, with the standard table | passes, in 0.29 seconds on x86-64 and 0.16 on ARM64 |
| D08 with the tiny table | passes, in 0.29 and 0.17 seconds |

`Reference runtime` passed for `8410d36` on x86-64 and on native ARM64, with Python
3.12.3 and CMake 3.31.6: [run 52007053013](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053013). On each runner, after llama.cpp is fetched at
the pinned revision and built with the two programs of this repository, and after the
steps of the reference run:

| Step | Result |
|---|---|
| the classes of the characters, read in the fetched source | 811 lines identical |
| the two tables, from these classes | 2 files identical, 8,328 and 4,473 bytes |
| `llama-tokenize` with the small vocabulary, three ways | 335 lines identical |
| `llama-tokenize` with the pinned model, two ways | 246 lines identical |
| `reference_pieces` on the 52 texts | 53 lines identical |
| the campaign | 133,481 texts (record 52, prompts 34, strings 111,150, mixes 20,000, characters 2,172, repeats 73) and 3,583,260 ends; the script stops unless both files have the SHA-256 of the owner's study |
| D11 without the campaign | fails: "set TACOSGPU_PIECE_CAMPAIGN to the folder of the campaign of pieces" |
| D11 on the campaign, with the standard table, then with the tiny one | passes twice, in 0.08 seconds or less each time |

So the ends that llama.cpp gives the campaign are the same when it is built on x86-64
and on ARM64, and are those that the study found with its own build.

The same three workflows had passed at `6121406`, before the attribute of `61ad01a`:
runs [52005641283](https://github.com/jeremienunez/tacosGPU/actions/runs/52005641283), [52005647816](https://github.com/jeremienunez/tacosGPU/actions/runs/52005647816), [52005647903](https://github.com/jeremienunez/tacosGPU/actions/runs/52005647903) and [52005647827](https://github.com/jeremienunez/tacosGPU/actions/runs/52005647827). At `9d4678e`, the first
commit pushed, `Core correctness` failed in its job `lint` alone: see
[the lint of the CI](#the-lint-of-the-ci).

## The speed, and where the read of a character is put

The CI runs `pieces` on its runners. These are shared machines and each figure is one
run: an order of magnitude. Medians in microseconds for one cut of a text of about
8 KiB, in the order `code`, `fr`, `mixed`, `cjk`, `thai`, `blanks`.

At `6121406`, in [run 52005647816](https://github.com/jeremienunez/tacosGPU/actions/runs/52005647816):

| Build | Standard table | Tiny table |
|---|---|---|
| x86-64 | 15.0, 11.5, 12.4, 14.1, 14.8, 11.9 | 15.6, 12.8, 15.8, 16.1, 16.2, 12.8 |
| ARM64 | 19.7, 16.3, 16.4, 17.0, 16.5, 18.0 | 17.8, 15.0, 19.3, 17.9, 17.8, 14.2 |
| WASM32 under Node.js 22.23.5 | 61.7, 48.9, 31.9, 22.7, 23.1, 64.3 | 35.0, 24.8, 27.3, 23.2, 23.6, 25.9 |

As WASM32 and on ARM64, the build with the tiny table was the faster one on the texts
made of ASCII, which read the pages of neither table. The local run of the page had
shown it as WASM32 for `code` and `blanks`, and the page said that the cause was not
looked for. It was looked for then, on throwaway copies, each build run in turn three
times on one core, the lowest median kept:

| Build | `code` | `fr` | `mixed` | `cjk` | `thai` | `blanks` |
|---|---|---|---|---|---|---|
| x86-64, standard | 77.5 | 55.5 | 50.5 | 40.2 | 40.6 | 49.5 |
| x86-64, standard, `read` always in line | 77.5 | 55.6 | 50.3 | 40.5 | 40.8 | 49.5 |
| x86-64, tiny | 79.9 | 60.1 | 69.7 | 59.5 | 60.8 | 50.3 |
| x86-64, tiny, `read` always in line | 82.4 | 60.4 | 70.1 | 59.3 | 60.7 | 50.4 |
| WASM32, standard | 107.9 | 64.5 | 57.2 | 37.4 | 39.6 | 118.1 |
| WASM32, standard, `read` always in line | 81.0 | 54.9 | 45.5 | 32.8 | 34.0 | 54.6 |
| WASM32, tiny | 85.6 | 61.2 | 78.7 | 70.8 | 70.2 | 55.3 |
| WASM32, tiny, `read` always in line | 85.0 | 61.4 | 78.7 | 70.2 | 69.9 | 55.8 |

- `read` gives the class of the character at a place; it was marked `#[inline]`, which
  asks and does not oblige. The WASM32 file with the standard table had 226 functions;
  with `#[inline(always)]` it has 225, and one of 2,405 bytes that was not there.
- The three other files — x86-64 with each table, WASM32 with the tiny table — are byte
  for byte the same with and without the attribute: the compiler put `read` in line
  there already.
- A first try kept the two steps of the standard table out of line, as the four of the
  tiny one are. As WASM32 it gained nothing on `code` and `blanks` (108.4 and 122.4)
  and lost on the four other texts; natively it lost on every text, from 2 to 42 %.

`61ad01a` makes `read` always in line. At `8410d36`, in [run 52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070):

| Build | Standard table | Tiny table |
|---|---|---|
| x86-64 | 14.8, 11.7, 12.4, 14.0, 14.7, 11.9 | 15.9, 12.8, 15.8, 16.1, 16.2, 12.8 |
| ARM64 | 15.2, 12.7, 14.6, 14.3, 14.6, 13.6 | 17.8, 15.0, 19.3, 17.9, 18.0, 14.3 |
| WASM32 under Node.js 22.23.5 | 29.6, 22.0, 19.4, 16.6, 16.9, 23.4 | 33.1, 24.2, 27.4, 23.3, 23.6, 26.1 |

In that run the standard table is the faster one on each text of each build. The
ARM64 build with the standard table changed too, which no local run could show. No
test holds a speed: these are two runs of shared runners, and no device of a user.

The figures of [the page](../../../docs/TOKENIZER.md#measured) are the run of `pieces` in the 24 local commands
below.

## Local environment

One shared virtual machine, x86-64, eight threads of a Xeon Platinum 8167M at 2.0 GHz,
Linux 6.12. rustc 1.95.0 and 1.81.0, Node.js 26.15.1, Python 3.9.25 and 3.12.16.
llama.cpp built at the pinned revision `868803eb50d0c014f8c68a6ab94a877e90920416`, with
`llama-tokenize` and `reference_pieces`; the pinned model file, 248,302,272 bytes. The
commands and the series of faults ran on two cores at the lowest priority; the builds
compared for the speed ran in turn on one core. Clippy 1.100.1 was installed after the
first run of the CI: see [the lint of the CI](#the-lint-of-the-ci).

## Local results

One run of 24 Rust commands on the tree of `61ad01a`, whose Rust sources, scripts and
records are those of the tested revision. Each ended as it must. The same 24 had run
once before, on the tree of `eade901`, before the two changes of code that the runners
asked for: each ended as it must there too.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passes |
| Clippy on every target, warnings as errors; the same with the feature `tiny-character-table` | pass, with Clippy 1.95.0, and after the run with Clippy 1.100.1 |
| `cargo test --workspace` | 83 passed, 7 ignored (the six scenarios on the real file and D11) |
| the tests of the core with the tiny table | 80 passed, 7 ignored |
| the release build; the two programs of the benchmark crate; `pieces` with each table | pass; `pieces` holds its texts and its pieces before any measure |
| the workspace tests with Rust 1.81.0; the core with the tiny table | 83 passed, 7 ignored; 80 passed, 7 ignored |
| the core checked for `wasm32-unknown-unknown`, with each table | passes |
| the tests of the core as `wasm32-wasip1` under Node.js, with each table | 80 passed, 7 ignored, twice |
| `pieces` as `wasm32-wasip1`, with each table | passes |
| D08 without the model file; D11 without the campaign | each fails, as it must, with the name of the variable to set |
| D08 on the pinned file, with each table | passes |
| D11 on the campaign, with each table | passes |

One run of 35 script commands on the tree of `eade901`; no script, record or workflow
changed after it. Fourteen of them under Python 3.9.25 and again under Python 3.12.16,
each with the same output:

| Command | Result under both |
|---|---|
| `check_bdd.py` | 79 mapped Rust tests, 12 future scenarios, 91 in all |
| `check_oracle.py`, `check_icm.py`, `check_layout.py`, `test_layout.py` | pass; 157 code files within 200 lines |
| `test_workflow_paths.py` | the real-model workflow: two lists of 33 paths, 7 scripts and 6 Rust tests, 67 altered workflows refused; the reference one: two lists of 15 paths, 10 scripts and 1 Rust test, 35 altered workflows refused |
| `test_tokenizer_table.py` | the committed tables are those of the record; 38 other cases refused |
| `test_reference_classes.py` | a small table is recorded; 30 other cases refused |
| `test_reference_tokens.py` | the record is kept; 68 other cases refused; the committed records hold with their texts |
| `test_reference_pieces.py` | the record is kept; 47 other cases refused; the committed record holds with its texts |
| `tokenizer_table.py --check` | 2 files identical, 8,328 and 4,473 bytes |
| `reference_classes.py`, on the source of llama.cpp at the pinned revision | 811 lines identical |
| `reference_tokens.py`, with the real `llama-tokenize` on the small vocabulary | 335 lines identical |
| `reference_pieces.py`, with the real `reference_pieces` | 53 lines identical |

Seven more, once, under Python 3.12.16:

| Command | Result |
|---|---|
| `reference_tokens.py`, with the real `llama-tokenize` on the pinned model | 246 lines identical, in 114 seconds |
| `reference_campaign.py`, with the real `reference_pieces` | 133,481 texts (record 52, prompts 34, strings 111,150, mixes 20,000, characters 2,172, repeats 73), 3,583,260 ends; the two files have the SHA-256 of the study, `825aef92…c9c8dd60` and `f15121ac…29fbfbfa`, and are byte for byte the campaign that D11 read |
| the five script tests of the earlier slices that the usual CI runs | pass |

## Where the expected values come from

No expected value of a test was written by the engine, nor computed by a script of this
repository.

| Value | Written by | Held against |
|---|---|---|
| the class of each character | `reference_classes.py`, which reads the table in the source of llama.cpp | the source again, in the reference workflow; the general category of `UnicodeData.txt` and the `White_Space` of `PropList.txt` of Unicode 15.1.0, compared once: see the [scope](01-scope.md) |
| the two tables | `tokenizer_table.py`, from that record | the SHA-256 of the two files of the owner's study; D03 with each |
| the tokens with the small vocabulary | `llama-tokenize`, driven three ways | the program again, in the reference workflow |
| the tokens with the pinned model | `llama-tokenize`, driven two ways | the program again; the tokens that the reference run recorded for its 20 prompts with `reference_run`; the 305 tokens that the study wrote for its 52 texts |
| the ends of the pieces | `reference_pieces`, which calls the cut of llama.cpp with its rules for `qwen2` | the program again; the SHA-256 of the ends that the study found for its campaign, with another build of llama.cpp; for each text under 10,000 bytes, the cut by the rules alone |

The third way to read the markers has no program of llama.cpp. For the small
vocabulary, the script gives `llama-tokenize` a second file in which each user-defined
marker is typed as a control marker. The test of the script holds that the two files
differ by these types alone.

## Deliberate faults in the Rust code

Each fault is one change of the source, made on a throwaway copy with its own build
folder; the usual tests of the core are run, and the scenarios that fail are noted.
With the standard table: **136 faults, 135 caught by a scenario of the usual run, 1
caught on the real file only.** Most of the series ran while the tests lacked two
cases; the two faults that these cases catch were run again after. The sources did not
change after the series but for a comment, and then for the attribute of `61ad01a`.

| Part | Faults | Caught by | Of which by one scenario alone |
|---|---|---|---|
| the alphabet of the stored texts | 10 | D01, D02, D04 to D07, D10 | D02: 5 |
| the keys | 11 | D01, D02, D04 to D07, D10 | D02: 10 |
| the types of the tokens | 4 | D02 | D02: 4 |
| the lengths of the rows | 4 | D01, D02, D04 to D07 | D02: 3 |
| the tokens | 8 | D01, D02, D04 to D07, D10 | D02: 7 |
| the markers | 11 | D01, D02, D04 to D07, D10 | D02: 6, D05: 2 |
| the merges of the file | 10 | D01, D02, D04 to D07, D10 | D02: 6 |
| the index | 4 | D01, D02, D04 to D07 | D02: 2 |
| the cut into pieces | 38 | D01, D02, D04 to D07, D09, D10 | D04: 8, D09: 1 |
| the classes | 6 | D01, D03, D04, D05, D07, D09, D10 | D03: 3 |
| the standard table | 2 | D03, D04, D09, D10 | |
| the queue of the merges | 4 | D01, D04, D05, D07, D10, the unit test | D04: 1, the unit test: 1 |
| the merges of a piece | 6 | D01, D02, D04, D05, D07, D10; D08 for one | D07: 1, D08: 1 |
| the row of the tokens | 2 | D01, D04 to D07 | D07: 1 |
| `encode` | 11 | D01, D05, D06, D07, D10 | D05: 7 |
| `token_bytes` | 5 | D02, D06, D10 | D02: 1, D06: 3 |

Four faults passed the first run of this series, on the tree before these lines:

| Fault | What it showed | Now |
|---|---|---|
| the long s is asked for its first byte only | `ŀ`, U+0140, begins with the same byte: no text held a letter that does | a text of the small record, `'ŀa`: D04 fails. D08 and D11 do not see it |
| a form feed is a line end | no text of the usual run held one between two letters | a line of D09: `a`, then the form feed with `b`. D11 saw it already |
| nothing is read in one step | the last 256 bytes of a table repeat its pages: the fault changes no class | removed from the list: it is no fault |
| a merge that waited is applied whatever its pair became | the small vocabulary has no four tokens that tell | caught by D08 alone, on the real file; said on the page |

The fault "the place is not looked at among equal ranks" of the queue gives the tokens
of every text of every record, the pinned file and the campaign included: the unit test
of the queue alone fails.

With the tiny table: **47 faults, each caught.** The 38 of the cut and the 6 of the
classes that both tables share, and 3 that only the tiny table has (a block, a page, a
leaf read at another place). 12 are caught by one scenario alone: D04 for 8, D03 for 3,
D09 for 1.

### On the real file

Five runs of D08 and D11 on throwaway copies, with the standard table:

| Copy | D08 | D11 |
|---|---|---|
| no fault | passes | passes |
| the long s is asked for its first byte only | passes | passes |
| a form feed is a line end | passes | fails |
| the place is not looked at among equal ranks | passes | passes |
| a merge that waited is applied whatever its pair became | fails | passes |

### An earlier series

Before the owner's study, on the first writing of the cut: 114 faults, 4 passed. Two
are in the table above. The two others have had their case since: a type of token that
shares its low byte with a type that is read (D02), and a white space that does not
stop at a carriage return (D04, D09, D10).

## Deliberate faults in the scripts

A tool reads each script and makes one fault for each control — a call of `require`, or
an `if` that stops: the control removed; each part of an `and` made true alone; each
part of an `or` made false alone; `<` exchanged with `<=`, `>` with `>=`; `==` with
`!=` in a control of one comparison. It deletes the compiled files before each run and
asks Python to write none.

On the scripts of the tested revision: **115 faults in seven scripts, each caught by
the test of its script.**

| Script | Faults | Series |
|---|---|---|
| `reference_classes.py` | 22 | second, Python 3.12.16 |
| `tokenizer_table.py` | 22 | second |
| `reference_campaign.py` | 8 | second |
| `vocabulary_file.py` | 17 | second |
| `reference_record.py` | 17 | second |
| `reference_pieces.py` | 16 | first, Python 3.9.25 |
| `reference_tokens.py` | 13 | first |

The first series, 116 faults under Python 3.9.25, let 21 through:

| Script | Passed | Now |
|---|---|---|
| `vocabulary_file.py` | 14: the script had no refusal test | 22 cases, and the largest number accepted, 4,294,967,295. Writing them showed a control that the script lacked: a key whose value is not of the type that the record gives it |
| `reference_record.py` | 3: a list of texts that is no list, an entry that is no object, a name that is no text | 4 cases |
| `reference_campaign.py` | 2: the count of the texts and their SHA-256, either of which hid the other | the count is gone: each text is written after its length, so the SHA-256 holds it. A case changes the last text and keeps the count |
| `tokenizer_table.py` | 1: 256 kinds of pages against 257 | a case for each |
| `reference_classes.py` | 1: more than one entry, against at least one | equivalent: the last entry is required, and the first must start at zero. The control now asks for one entry |

The second series ran the five changed scripts again, on a fresh copy under Python
3.12.16: 86 faults, each caught.

The tool makes no fault in a regular expression, in an `except`, or in what a script
computes outside a control. No script of this slice computes a token or an end.

## Measured once, held by no test

- The tokens that the owner's study computed, with another program, for the first
  131,236 texts of its campaign: 1,110,404 tokens. A throwaway program gave them to the
  engine on the pinned file, with each table: the same tokens, and each text found
  again from its tokens.
- The 305 tokens that the study wrote for its 52 texts: `llama-tokenize` gives them on
  the pinned model.
- A copy of the pinned file in which the six user-defined markers are typed as control
  markers, given to `llama-tokenize` told not to read them: for the 122 texts of the
  record, 3,445 tokens, those of the engine with `Markers::AsText` on the pinned file.
- The Rust prototype of the study, built here for the first time: its tests pass with
  each of its tables, with Rust 1.81.0 and 1.95.0.
- The six texts of the benchmark given to `reference_pieces`: 9,463 pieces and the
  checksums that the benchmark holds.
- The letters, the numbers and the white spaces of the record are those of Unicode
  15.1.0, compared with its data files: see the [scope](01-scope.md).

## The lint of the CI

The first run of the CI on this branch, at `9d4678e`, failed in its job `lint`, and
passed in its five other jobs. The CI installs the current stable Rust, 1.100.1; its
Clippy has a lint, `some_filter`, that the Clippy 1.95.0 of the development machine
does not have. It refused one line of [tests/pieces.rs](../../../crates/tacosgpu-core/tests/pieces.rs):
`Some(x).filter(|_| condition)`.

- Clippy 1.100.1 was installed beside the two other toolchains. On `9d4678e` it fails on
  that line, and with `--keep-going` on no other line of any target.
- `6121406` writes the line as `condition.then(|| x)`: the same list, and the text of a
  line is written only for a cut that differs. Clippy 1.100.1 then passes on every
  target, with each table; `cargo fmt --check` passes with both versions; D09 passes
  with Rust 1.95.0 and, with the tiny table, with Rust 1.81.0.
- The job `lint` passes at `6121406` and at `8410d36`.

The local validation ran its Clippy with the version that was installed, not the one
of the CI: it could not see this.

## A fault of my own handling

The first run of the faults on the real file was started without the compiler on its
path. Each fault was written as tested, with no scenario failing and none passing: an
empty result that the list should have refused. It was run again; the table of
[On the real file](#on-the-real-file) is that second run, where the copy without a
fault passes both scenarios.

## Limits of this evidence

- **A text given whole.** Nothing here shows a conversation written by a template, a
  text that arrives in parts, or a text put back together from several tokens.
- **llama.cpp at one revision, built three times**: here, on the x86-64 runner and on
  the ARM64 runner. Its tokens and its cut are the reference; nothing compares them
  with the tokenizer of the publisher, which composes characters first.
- **`Markers::AsText` on the pinned file**: D08 holds 111 texts against the tokens of
  another way, and the 11 others only as giving no marker and their text again. That
  these 11 give the tokens of llama.cpp is a measure made once.
- **One property on the real file alone, one on a unit test alone**, as said above.
- **The campaign is not in the repository.** D11 runs in the reference workflow, and
  locally only where llama.cpp is built.
- **The faults are those that I thought of**, in the Rust code, and those that one tool
  makes in the controls of the scripts. The series of the Rust code ran before the two
  last changes of code, and was not run again: one rewrites a line of a test, the
  other is an attribute, after which three of four builds are the same files. The 29
  faults of `reference_pieces.py` and `reference_tokens.py` ran in the first series
  only: these two scripts did not change after it, and their tests only gained cases.
- **No speed is held by a test**, and none was measured on a device of a user.
- **`SizeOverflow`**: no test reaches these refusals.
- **Clippy**: the local machine had another version than the CI. The version of the CI
  is now installed beside it; nothing pins it, and a newer one may ask for more.
