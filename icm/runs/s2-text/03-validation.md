# TG-005 validation — a text through the model

Tested revision, 2026-12-27, branch `feature/tg-005-text`: `6ab2487`, the head when
[pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29) was opened. The last commit that changes Rust code is
`be30d18`, a Rust test `b2fe9bf`, a script or its test `55e7e38`, a workflow `7543640`.
On GitHub runners and on one local machine. The records of the run were committed after
it and change none of these.

## CI on native runners

`Core correctness` passed for `6ab2487` with rustc 1.100.1 and Python 3.12.3:
[run 52083212208](https://github.com/jeremienunez/tacosGPU/actions/runs/52083212208) on the push and [run 52083339867](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339867) on pull request 29 (#29), six jobs
each. What each job printed is the same in both runs.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | `text_fingerprints.py --check`: 207 lines identical. Its test passes: the record written again; 215 altered records refused; the committed record starts from the value of the standard. The test of `reference_chat.py` passes without the part that needs the pinned template, which no job of this workflow fetches: the record kept, 77 other cases refused, the two committed records hold with their conversations. `test_workflow_paths.py`: two identical lists of 36 paths for the workflow of the real model, its 9 scripts and its 8 Rust tests in both, 68 altered workflows refused; two lists of 20 paths for the reference one, 44 altered workflows refused. `check_bdd.py`: 96 mapped Rust tests, 12 future scenarios, 108 in all. `check_layout.py`: 176 code files within 200 lines. The workspace tests: 98 passed, 9 ignored; the core with the tiny table: 95 passed, 9 ignored |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps, lines and counts |
| `wasm-test` | the tests of the core as `wasm32-wasip1` under Node.js 22.23.5: 95 passed, 9 ignored, with the standard table and again with the tiny one |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown`, with each table |
| `lint` | `cargo fmt --all --check`, then Clippy 1.100 on every target with warnings as errors, with each table |
| `minimum-rust` | the workspace tests with rustc 1.81.0, 98 passed and 9 ignored; the core with the tiny table, 95 passed and 9 ignored |

The nine tests ignored are the eight scenarios on the real file, X10 among them, and
D11. X01 to X09 are among those that pass, by name, in each of these runs: on x86-64, on
ARM64, as WASM32 and with Rust 1.81, with each table. The scripts of the earlier slices
find their records again in the same jobs.

`Reference runtime` passed for `6ab2487` on x86-64 (AMD EPYC 9V74) and on native ARM64
(Neoverse-N2), with CMake 3.31.6, GCC 13.3.0 and Python 3.12.3: [run 52083339744](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339744). On each
runner, after the steps of the earlier slices, which pass (the reference run found
again, the tokens of `llama-tokenize`, 335 and 246 lines identical, the campaign of the
pieces, D11 with each table, failing first without its campaign):

| Step | Result |
|---|---|
| the three reference programs built with llama.cpp at the pinned revision, `reference_chat` among them | built; the build left the pinned source as it was |
| `reference_chat.py --check`, the small vocabulary with the pinned template, read three ways | 374 lines identical |
| `reference_chat.py --check`, the pinned model, read two ways | 356 lines identical |
| the test of that script, with the pinned template | passes, and says so: 84 other cases refused, with the part that needs the pinned template |

Both committed records of the conversations are therefore what llama.cpp writes on
x86-64 and on ARM64. They were first written on the local machine, with another
compiler.

`Real model import` passed for `6ab2487` on x86-64 and on native ARM64, with rustc
1.100.1 and Python 3.12.16: [run 52083339745](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339745). On each runner, after the steps of the earlier
slices, which pass (G01, M08, R05, V04, B07, D08 with each table and S08, each failing
first without the file; S08 prints the largest distances of its own validation,
2.861023e-5 and 4.8828125e-4):

| Step | Result |
|---|---|
| X10 without the model file | fails: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| X10 on the whole pinned file | passes, in 31.94 seconds on x86-64 and 52.19 on ARM64 |

## X10 on three machines

X10 prints the two highest scores after the conversation and after its answer. Rust
prints the shortest decimal that gives a 32-bit number back, so equal lines are equal
numbers: the four scores are the same on the three machines.

| Machine | After the 33 tokens of the conversation | After the token of its answer | Time of the test |
|---|---|---|---|
| local, x86-64, one core at the lowest priority | token 10331, 23.883062 ahead of 19.453402 | token 151645, 18.836905 ahead of 17.215971 | 308.64 s, then 477.05 s |
| runner x86-64 | token 10331, 23.883062 ahead of 19.453402 | token 151645, 18.836905 ahead of 17.215971 | 31.94 s |
| runner ARM64 | token 10331, 23.883062 ahead of 19.453402 | token 151645, 18.836905 ahead of 17.215971 | 52.19 s |

Token 10331 is `Blue`, 4.43 ahead of the next score; token 151645 is the end token, 1.62
ahead. The test holds which token is highest, not by how much. These two tokens are the
whole answer that the reference run recorded for this conversation.

The local test ran twice. The first run, 308.64 seconds, was on the code before its
last two changes: [the branch removed](02-implementation.md#against-the-scope) for a system message in the first place,
and the two steps more of X06 where a count is 32 bits. The second, 477.05 seconds while
the machine was busy with other work, was on the code as committed. Asked to run without
the file, the test fails there too.

The times are one run each, 34 tokens and two rows of scores, on shared machines: an
order of magnitude. About 0.9 second for a token on the x86-64 runner, 1.5 on the ARM64
runner, 9 on one core of the local machine at the lowest priority. No test holds a
speed.

## Local environment

One shared virtual machine, x86-64, eight threads of a Xeon Platinum 8167M at 2.0 GHz,
Linux 6.12. rustc 1.95.0 and 1.81.0, Clippy 1.95.0 and 1.100.1, Node.js 26.15.1, Python
3.9.25 and 3.12.16. The pinned model file, 248,302,272 bytes, and the pinned chat
template, 4,063 bytes; llama.cpp at the pinned revision
`868803eb50d0c014f8c68a6ab94a877e90920416`, built with `zig c++`. The commands and the
series of faults ran on two cores at the lowest priority, X10 on one.

## Local results

The Rust commands ran in two steps, because the code changed twice after the first.

On the tree before the last two changes, each once:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passes |
| Clippy on every target, warnings as errors; the same with the feature `tiny-character-table` | pass, with Clippy 1.95.0 and with Clippy 1.100.1 |
| `cargo test --workspace` | 98 passed, 9 ignored |
| the tests of the core with the tiny table | 95 passed, 9 ignored |
| the workspace tests with Rust 1.81.0; the core with the tiny table | 98 passed, 9 ignored; 95 passed, 9 ignored |
| the core checked for `wasm32-unknown-unknown`, with each table | passes |
| the tests of the core as `wasm32-wasip1` under Node.js, with each table | 95 passed, 9 ignored, twice |
| X10 without the model file, then on the file | fails as it must; passes |

On the code as committed, what the two changes touch:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passes |
| Clippy 1.100.1 on every target, with each table | passes |
| the four test files of X01 to X09, with each table | pass |
| the same four with Rust 1.81.0 and the tiny table | pass |
| the test file of X02 to X06 as `wasm32-wasip1` | passes: the only place where the two new steps of X06 run |
| X10 on the file | passes: the second line of [X10 on three machines](#x10-on-three-machines) |

The whole workspace was not run again locally on the code as committed: the CI ran
everything on `6ab2487`, on four targets.

`82437e0` adds the folder of the conversation before the folder of the text exists. That
state was copied apart, with a build folder of its own: it compiles and passes Clippy
1.100.1. No runner built it.

Twelve script commands on the tree of `6ab2487`, under Python 3.9.25 and again under
Python 3.12.16, each with the same output:

| Command | Result under both |
|---|---|
| `check_bdd.py` | 96 mapped Rust tests, 12 future scenarios, 108 in all |
| `check_oracle.py`, `check_icm.py`, `check_layout.py`, `test_layout.py` | pass; 176 code files within 200 lines |
| `test_workflow_paths.py` | the lines of the CI, above |
| `text_fingerprints.py --check` | 207 lines identical |
| `test_text_fingerprints.py` | passes, in 37 seconds |
| `reference_chat.py --check`, the small vocabulary, with the program built here | 374 lines identical |
| `reference_chat.py --check`, the pinned model, with the program built here | 356 lines identical |
| `test_reference_chat.py` without the pinned template | passes; 77 other cases refused |
| `test_reference_chat.py` with the pinned template | passes; 84 other cases refused |

## Where the expected values come from

No expected value of a test was written by the engine.

| Value | Written by | Held against |
|---|---|---|
| the SHA-256 of 205 messages: every length from 0 to 200 bytes, then 1,000, 4,063, 65,536 and 100,000 | `text_fingerprints.py`, from the `hashlib` of Python | four values of the standard, typed in X01 and written by no script: the empty message, `abc`, the message of 56 letters and a million letters `a`. The test of the script holds the first line of the record to the first of them |
| the SHA-256 of the pinned template | the page of the model, which pins the file by its size and its SHA-256 since TG-002 | X01 reads the page; X10 reads the template in the real file |
| the tokens of 31 conversations with the small vocabulary, read three ways, and the parts that the template wrote | llama.cpp at the pinned revision, through `reference_chat`: it runs the template that the file stores and cuts each part and the whole text | written again on both runners, 374 lines identical |
| the tokens of 33 conversations with the pinned model, read two ways | the same program, on the pinned file | written again on both runners, 356 lines identical. Its three first conversations are prompts of the reference run: the script requires the tokens that `reference_run` recorded for them |
| the 33 tokens of `chat-with-system`, and the two tokens of its answer | the reference run of TG-002, by another program, `reference_run` | X10 reads that record, not the one of the conversations, for the tokens that go through the model |
| what a text cut in pieces gives back, bad bytes included | `String::from_utf8_lossy` of the standard library of Rust, on the whole text | X08, for each of 2,944 cuts |
| the tokens of the two texts whose tokens share characters | `llama-tokenize`, in the record of the tokenizer | X10 |

The layout that the engine writes was typed by hand from a reading of the template. It
is held by the records alone: nothing in the engine runs the template, and the text of
the template is nowhere in the repository.

The refusals of a conversation, of a row and of a text in parts are held by Rust tests
alone. For the two conversations that the engine refuses, the record shows what
llama.cpp writes, and X05 requires that the engine refuses them.

## Deliberate faults in the Rust code

Each fault is one change of the source, made on a throwaway copy with its own build
folder; the test file of the part is run, and the scenarios that fail are noted. The
copy without a fault passes. **72 faults: 71 caught, 1 that changes nothing.** The
series first ran while the code was written, 69 faults then 3; it ran again, whole and
once, on the sources of `6ab2487`, and gave the same lines. That last run is the one
counted here.

| Part | Faults | Caught by | Of which by one scenario alone |
|---|---|---|---|
| what is read as the template and what as a text | 4 | X02 to X06 | |
| the layout: the new line after a role, the end of a turn, the think block of the answer, the answer opened, the role written | 5 | X02 to X06 | |
| the vocabulary looked at: the end token, each of the four markers, a marker cut in several tokens, the second marker taken for the end token | 7 | X02 to X06 | X02: 6 |
| the refusals of a conversation | 5 | X02 to X05 | X05: 3 |
| the size looked at before another refusal | 2 | X06, as WASM32 | X06: 2 |
| the row of the tokens: its count, an empty row, a row of the exact length, a short row, the place of each part | 5 | X03 to X06 | X06: 2 |
| the size of a conversation: the bound, the sum that wraps, each of its three terms left out | 6 | X06, as WASM32 | X06: 6 |
| the template of a file: any template taken, one bit of the fingerprint, the two refusals of the key called by another name | 4 | X02, X03 | X02: 3, X03: 1 |
| the length of a working row | 3 | X03, X06; 1 not caught | X06: 1 |
| `sha256` | 9 | X01 | |
| `JoinedText` | 8 | X07 | X07: 8 |
| `TextOut` | 14 | X08 | X08: 14 |

"Alone" is among the scenarios of the test file that ran: X02 to X06 for the
conversation, X07 and X08 for a text. X01 is alone in its file. X09 and X10 ran for no
fault.

Eight faults are in controls that only a 32-bit count reaches, and ran as WASM32
alone. A test that fails there stops the run, so each ran on one thread and its output
was read. Natively the bound of a conversation is near 2^61 bytes, which no test can
reach.

### The control with no edge

The fault that is not caught makes a `<=` a `<` in `working_len`: a length of
`isize::MAX / 4` numbers would be refused. A working row has seven numbers per byte, and
`isize::MAX / 4` is a multiple of seven on neither width that the engine runs on: 2^29
− 1 leaves a remainder of 3, and 2^61 − 1 a remainder of 1. No length that the function
computes is that number, so both writings refuse the same texts. X06 holds the longest
text that has a row and the first that has none, on each width. The control was left as
it is: it states the bound of the scope, and a wider machine could reach it.

## Deliberate faults in the scripts

One change at a time on the throwaway copy. Each control of the two scripts of the
conversations is removed — a call of `require`, or an `if` that stops — and each part
of a compound control is removed alone, each side of a bound too. The constants that
fix the template, the conversations of the reference run and the rule of the messages
are altered, and the two runs of the program are made the same run. The test of the
script is run with the pinned template. The list was made by hand, from a reading of
each script: no tool wrote it.

First series, on the tests as first written, under Python 3.9.25: **43 faults, 38
caught, 5 passed.**

| Script | Faults | Caught | Passed |
|---|---|---|---|
| `reference_chat.py` | 30 | 27 | 3 |
| `reference_chat_answer.py` | 10 | 8 | 2 |
| `text_fingerprints.py` | 3 | 3 | |

Four of the five showed a case that the test did not hold. `55e7e38` adds each:

| Fault | What the script then took | Case added |
|---|---|---|
| the list of the conversations may be anything that is not empty | a table in the place of the list | "a table in the place of the list" |
| an entry may be anything with a name | a text in the place of an entry | "an entry that is a text" |
| a message may be anything with two fields | a list of a role and a text | "a message that is a list of its two fields" |
| a conversation may have any number of parts | an answer of the program with 1,001 parts | the stand-in answers 1,001 parts: "last: 1001 parts" |

The fifth changes nothing. It removes the control that an answer does not stop inside a
text. The next lines then read the text shorter than its stated length, and the control
that follows refuses the answer with the same words: the test cannot tell them apart,
and neither can a caller.

Second series, the 43 faults again and once, on the scripts and the tests of `6ab2487`,
under Python 3.12.16: **42 caught; the one that changes nothing passes.**

Two controls had no fault in that list: a model that is no file, in `reference_chat.py`,
and a program that is no file, in `reference_chat_answer.py`. Each was removed while
this record was written, under Python 3.12.16, and each is caught by a case that the
test already had. **45 faults in all: 44 caught, 1 that changes nothing.**

Two branches have no fault. The one that refuses a template that is no text is reached
by no file: a file of the pinned SHA-256 is the pinned text. The one for a program that
cannot be started, or that does not end in time, is reached by no case of the test.

## Limits of this evidence

- **One template.** The layout is held for the template of the pinned model, on 31
  conversations with a small vocabulary and 33 with the pinned one. A message is a role
  and a plain text: no tool, no picture, no thinking kept, no answer to continue.
- **One conversation through the model**, of 33 tokens, and one token of its answer.
  X10 holds which token is highest after each, not the scores: the reference run rounds
  to 8 bits before each product. The distance to it is TG-006.
- **Nothing chooses a token.** X10 reads the highest score in the test itself. No
  sampler, no loop, and S01 stays planned.
- **Where a count is 32 bits, WASM32 alone.** The bound of a conversation and its place
  among the refusals are held by the `wasm-test` job and by one local run. Natively they
  compile and are reached by no test.
- **A conversation of 536,870,911 bytes is never cut into tokens.** X06 gives `write`
  512 messages that point into one text of a megabyte, and an empty working row: the
  control of the size passes, and the first piece is refused for the working row. That
  the engine could then write such a conversation is not shown.
- **The lengths that `RowTooShort` gives are not held against `isize::MAX`.** The page
  says so.
- **The faults are those that I thought of.** In the scripts they follow the controls;
  what a script computes outside a control is held by the Rust tests that read its
  record.
- **The first full local run of the Rust commands is on the code before its last two
  changes.** After them, what they touch ran locally, and everything ran in CI.
- **No speed is held by a test.** The times above are one run each on shared machines.
- **`reference_chat` was built locally with `zig c++`, on the runners with GCC.** The
  records are the same lines with both. No other compiler, and no other revision of
  llama.cpp, was tried.
- **Clippy**: the version of the CI is installed beside the local one; nothing pins it,
  and a newer one may ask for more.

## Review of pull request 29

The owner reviewed [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29) at `6ab2487`: four remarks of the third
priority, two on `conversation/write.rs` and two on the scripts of the conversations.
The correction is commits `8ac3211` to `dd79aba` of `correction/tg-005-text/pr-29`, cut
from the feature branch at `463fa0f` and proposed as [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30) into the
feature branch.

As the owner asked, the local checks are those of what the changes touch. The 72 faults
in the Rust code and the 45 in the scripts above were not run again, the whole core was
not run locally as WASM32, and the tests alone were not pushed apart to see them fail on
the runners: their failures are local.

### Before the correction

The tests of `8ac3211` and `842acd0`, before any correction:

| Test | Answer |
|---|---|
| X02 natively, the marker that ends a turn followed by a new line as token 280 | fails: the conversation of `Hello` is `1, 272, 19, 269, 280, 1, 106, …`, 20 tokens for 21, and the end token 2 is not among them |
| X04 natively, the same vocabulary | fails for `looks-like-a-turn`: token 280 is written once |
| X06 as `wasm32-wasip1` under Node.js 26.15.1 | fails for 76,695,845 letters: `left: Err(Tokenizer(WorkingTooShort { numbers: 536870915 }))`, `right: Err(SizeOverflow)` |
| `test_reference_chat.py`, six files of the reference run | none refused as it must be: four are taken and a record is written, one ends in an `IndexError`, one is refused with other words |
| the same test, the program named `./reference_chat` or `reference_chat` from its folder | fails twice: `[Errno 2] No such file or directory: 'reference_chat'` |

The last step of X02, a new line and the word `assistant` as markers 280 and 281, was
written after the correction. On the engine as it was before, it fails too: 15 tokens
for 21, each new line of the template as token 280 and the role of the answer as 281.

llama.cpp takes the longer marker as well. Asked once, on the local machine, with the
small vocabulary and token 280, `reference_chat` gives the same 20 tokens for `Hello` as
the engine gave, and 34 for 36 for `looks-like-a-turn`, without the end token in either.
No record of the repository holds this. In the pinned vocabulary, 26 tokens of 151,669
are not ordinary: apart from the four markers themselves, none holds one of them and
none is written inside what the template writes, by a throwaway reading of the file.

### After the correction, locally

Once each, on one or two cores at the lowest priority. The whole workspace ran on the tree
of `fcac9cd`; the two commits after it add the last step of X02 and change two comments
of the core, and what they touch ran again.

| Command | Result |
|---|---|
| on the tree of `fcac9cd`: `cargo fmt --all --check`; Clippy 1.100.1 with `-D warnings`, with each table of the classes | clean |
| `cargo test --workspace --locked --offline`, Rust 1.95.0 | 98 passed, 9 ignored |
| the tests of a conversation with Rust 1.81.0, with each table | 5 passed, twice |
| the tests of a conversation as `wasm32-wasip1` under Node.js 26.15.1, with both corrections of the core and before the last step of X02 | 5 passed, 27.54 s |
| `test_reference_chat.py`, Python 3.9.25 and 3.12.16 | passes: 84 other cases refused without the pinned template, 91 with it, seven more than before |
| `reference_chat.py --check` with the program built here, named from its folder | 374 lines identical under both Pythons; 356 lines identical under 3.12.16 |
| X10 on the pinned file, one core | passes in 349.25 s; the two lines that it prints are those [of the table above](#x10-on-three-machines), digit for digit |
| on the tree of `1503071`: the format, Clippy 1.100.1 with each table, the tests of a conversation with Rust 1.81.0 and with the tiny table | clean; 5 passed each |
| `check_bdd.py`, `check_layout.py`, `check_icm.py`, `test_workflow_paths.py`, both Pythons | pass: 96 mapped tests, 12 planned; 176 code files within 200 lines |

Faults, each made once and alone in a throwaway copy with its own build folder, by a
program that is not in the repository:

| Fault | Caught by |
|---|---|
| the marker that opens a turn not written; the one that ends it not written | X02, X03, X04, X06, each |
| the two markers of the think block swapped | X03, X04, X06 |
| a marker counted only when the row has room for it | X02 to X06 |
| the end of a turn read again with its new line | X02, X04 |
| the new lines read with markers; the role of the answer read with markers | X02 alone, at its last step, each |
| the arm of `SizeOverflow` removed; its bound the one of the machine; half the bound | X06 as WASM32, each |
| the fields of a line of tokens not counted; a field more taken; a cut line taken; a prompt stated twice taken | `test_reference_chat.py`, each |
| the program run as it is named | `test_reference_chat.py` |

15 faults, each caught. Not in the list: `>=` for `>` in the arm. It changes nothing by
construction: a working row is a multiple of seven numbers, and a quarter of
`isize::MAX` is a multiple of seven on neither width.

### On the runners: a failure, then a pass

On `1503071` the core workflow failed twice, on the push ([52089781382](https://github.com/jeremienunez/tacosGPU/actions/runs/52089781382)) and on the pull
request ([52089928297](https://github.com/jeremienunez/tacosGPU/actions/runs/52089928297)), in the `wasm-test` job alone: X02 to X05 pass, then Node.js
stops inside X06, `signal: 11, SIGSEGV`. The five other jobs passed in both, and so did
`Reference runtime` ([52089928339](https://github.com/jeremienunez/tacosGPU/actions/runs/52089928339)) and `Real model import` ([52089928308](https://github.com/jeremienunez/tacosGPU/actions/runs/52089928308)).

The local run had used Node.js 26.15.1; the runner has 22.23.5. With that version the
failure comes back locally, and it is not the engine: a program of a few lines that
holds one text and nothing of this repository stops the same way.

| Program, as `wasm32-wasip1` | Node.js | Result |
|---|---|---|
| a text of 1, 16.8, 20, 24 or 28 million bytes | 22.23.5 | passes, one run each |
| a text of 33.6, 67.1 or 76.7 million bytes | 22.23.5 | SIGSEGV, one run each |
| a text of 76,695,845 bytes, six runs more | 22.23.5 | SIGSEGV six times |
| the same with `--no-incremental-marking` | 22.23.5 | passes six times |
| the same, without the option and with it | 26.15.1 | passes, one run each |
| the tests of a conversation, with `--no-incremental-marking` | 22.23.5 | 5 passed, 22.19 s |

That the collector of Node.js starts marking while the program runs is what the option
turns off; the fault inside Node.js itself was not looked for. `dd79aba` gives the option
to the command of the tests. On `dd79aba`, each workflow passed at its first attempt:

| Run | Result |
|---|---|
| `Core correctness`, [52090988857](https://github.com/jeremienunez/tacosGPU/actions/runs/52090988857) on the push and [52090990961](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990961) on pull request 30 | six jobs each. For the two tables together, 193 passed and 18 ignored on x86-64, on native ARM64 and with Rust 1.81.0; 190 and 18 as WASM32 under Node.js 22.23.5. X01 to X09 are printed `ok` twice in each of the four. The step of X06 where a count is 32 bits runs in `wasm-test` alone. `test_reference_chat.py` passes on both Linux runners, 84 other cases refused |
| `Reference runtime`, [52090990972](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990972), x86-64 (AMD EPYC 9V74) and native ARM64 (Neoverse-V3) | llama.cpp writes both records of the conversations again, 374 and 356 lines identical; the test of the script passes with the pinned template, 91 other cases refused; the earlier records and D11 pass |
| `Real model import`, [52090991023](https://github.com/jeremienunez/tacosGPU/actions/runs/52090991023), x86-64 and native ARM64 | X10 fails without the file and passes with it, in 40.67 s and 52.15 s, with the four scores of before, digit for digit; G01, M08, R05, V04, B07, D08 and S08 pass, S08 at the distances of its own validation |

The commit of the records after `dd79aba` changes no code, test, workflow or fixture:
the records of this run, the status documents and two sentences of pages. It carries
`[skip ci]`: the checks ran on the code that it leaves unchanged.

### Limits of this correction

- **The arm of `SizeOverflow` is held as WASM32 alone**, by the `wasm-test` job. Where a
  count is 64 bits no text is that long.
- **The longer marker is held on the small vocabulary alone**, changed by the test. No
  file known has such a marker.
- **What llama.cpp writes with token 280 was asked once and is in no record.** A change
  of the pinned revision would not show it.
- **The faults of the slice were not run again**, though the correction replaced lines
  of `write.rs` that some of them altered. The 15 faults above are those of the new lines.
- **The WASM32 tests no longer run Node.js with its default settings.** Without the
  option, a WASM program that holds more than about 32 MB may stop under Node.js 22: the
  pinned model file is 248 MB. No program of this repository runs the pinned model as
  WASM32 yet, and no browser was tried.
- **`encode`, used alone, still names the working row that no row can be.** It joins
  `Tokenizer::working_len` among the lengths held against `usize` alone.
- **`reference_pieces.py`, `reference_tokens.py` and `reference_outputs.py` run their
  program as it is named.** Read in their source; none was run that way.
- One branch that the [faults in the scripts](#deliberate-faults-in-the-scripts) left without a case now has one: a program
  that cannot be started. A program that does not end in time still has none.
