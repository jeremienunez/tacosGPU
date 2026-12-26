# TG-005 validation — the weights of a model, as the views that the operators read

Tested revision, 2026-12-26, branch `feature/tg-005-model-weights`: `78eecb4`, the last
commit that changes code, tests, workflows or pages. On GitHub runners and on one local
machine. The records of the run were committed after it and change none of these.

## CI on native runners

`Core correctness` passed for `78eecb4` with rustc 1.100.1 and Python 3.12.3:
[run 51868781586](https://github.com/jeremienunez/tacosGPU/actions/runs/51868781586) on the push and [run 51868867030](https://github.com/jeremienunez/tacosGPU/actions/runs/51868867030) on pull request 22 (#22), six jobs
each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the script reproduces the 60 lines of the record of the small weights, and its test passes: 71 files cut, 192 scales and gains that are no number, 8 orders of two faults, 13 finite extremes read, 10 wrong values of the mirrors refused by the exact checks, 67 wrong draws and altered records, 3 manifests refused by the configuration first, 2 overlong files, the manifest and the record opened once each; the scripts of the earlier slices still match their 38, 38, 137, 268 and 54 lines and the memory figures their 11; registry (61 mapped, 12 future, 73), oracle, ICM and layout checks; `bdd_v01_small_model_views`, `bdd_v02_views_in_operators` and `bdd_v03_weights_refused` pass with the 59 other tests of the core, the unit test of the 1-bit view and the doctest; V04 reported as ignored, with G01, M08 and R05; release build and both benchmark smoke runs |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The script, in Python on ARM64, writes the same 60 lines; the Rust tests build the same file and find them |
| `wasm-test` | the three tests of `tests/weights.rs` and the unit test pass as `wasm32-wasip1` under Node.js 22.23.5, with the 59 other core tests |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, V01 to V03 and the unit test included |

`Real model import` passed for `78eecb4` on x86-64 and on native ARM64, with Python
3.12.16: [run 51868866991](https://github.com/jeremienunez/tacosGPU/actions/runs/51868866991). On each runner, in this order:

| Step | Result |
|---|---|
| the reference reader rebuilds the manifest of the pinned file | 348 lines identical |
| G01 without the file, then on it | fails, then passes |
| the memory figures from that manifest; M08 without the file, then on it | 11 lines identical; fails, then passes |
| the configuration from that manifest; R05 without the file, then on it | 38 lines identical; fails, then passes |
| V04 without the file | fails: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| V04 on the whole pinned file | passes, in 4.2 seconds on x86-64 and 2.4 on ARM64: 197 tables and 113 gains, each with the line of the manifest that the same job has just rebuilt; 242,357,152 bytes, 13,436,752 scales and 123,904 gains; the directory alone gives the configuration and `TensorTruncated` for the table of tokens |

## Local environment

Linux 6.12 x86-64, commands pinned to 2 cores at low priority. rustc and cargo 1.95.0,
rustc 1.81.0 for the declared minimum version, Python 3.9.25 and 3.12.16, Node.js
26.15.1 for the WASI runner. Offline, locked dependencies.

## Local results

One run of 52 commands on the tree of `f374b3a`. All 52 passed.

| Command | Result |
|---|---|
| `python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv` | 60 lines identical, under Python 3.9.25 and 3.12.16 |
| `python3 scripts/tests/test_model_weights.py` | passed under both, with the counts of the CI run; 69 seconds under 3.9, 51 under 3.12 |
| `python3 scripts/model_configuration.py --check …` for both records, `tests/test_model_configuration.py` | 38 lines identical twice; passed, under both |
| `python3 scripts/model_memory.py --check …`, `tests/test_model_memory.py` | 11 lines identical; passed, under both |
| the oracles of the operators, of the positions and of the attention, `--check`, and their tests | 137, 268 and 54 lines, with the largest distances of their slices; passed, under both |
| `python3 scripts/check_bdd.py` | 61 mapped Rust tests, 12 future scenarios, 73 total, under both |
| `python3 scripts/check_oracle.py`, `check_icm.py`, `check_layout.py`, `tests/test_layout.py` | passed; 121 code files within 200 lines |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning, both crates checked again after their sources were touched |
| `cargo test --workspace --locked --offline` | 7 + 17 + 4 + 9 + 4 + 9 + 9 + 3 tests, 1 benchmark test and 1 doctest passed; 4 ignored (G01, M08, R05 and V04 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | the same 62 core tests passed, the 3 of the weights included |
| `cargo build --workspace --release --locked --offline`, `cargo test --release … -p tacosgpu-core` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |
| R05 and V04 without the file | each fails: "set TACOSGPU_BONSAI_GGUF" |
| R05, M08, G01 and V04 on the pinned file of 248,302,272 bytes | each passes; V04 in 7.4 seconds |

Three commits follow `f374b3a`. `620529b` removes a bound in `model/weights.rs`,
`96c9b6e` adds a unit test to `q1.rs`, `78eecb4` changes two pages. No script, fixture
or workflow changes. The Rust commands were run again on the tree of `96c9b6e`:

| Command | Result |
|---|---|
| `cargo test --workspace --locked --offline` | 65 passed, 4 ignored: the 62 above, the new unit test, the benchmark test and the doctest |
| `cargo +1.81.0 test --workspace --locked --offline` | the same |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | 64 passed, 4 ignored |
| `cargo check … --target wasm32-unknown-unknown`, `cargo test --release … -p tacosgpu-core` | passed |
| `cargo fmt --all --check`, Clippy with warnings refused | clean |
| V04 on the pinned file | passes, in 7.5 seconds |
| `python3 scripts/check_layout.py`, `check_bdd.py`, `git diff --check` | 121 code files within 200 lines; 61, 12, 73; clean |

## Two writings, one result

The crate and the Python script each build the file of the small model and each read
it. Neither reads the other.

- The script wrote the 60 lines of the record under both Pythons, byte for byte the
  same, before the Rust tests existed.
- The Rust tests build the file from the 24 `payload` lines of the record, with the
  directory builder of the first slice, and find the length of 192,768 bytes and the
  fingerprint `b59f14741d0b78c9` that the script states for its own bytes. Only then
  are the views compared.
- V01 finds the 24 lines of the views, V02 the lookup and the 9 normalizations, word
  for word. They passed at the first run.
- The reading back in Python goes through the reader of the first slice of the reader,
  which shares no code with the crate. Each weight is then held to the word of its
  scale, read from its bits by a function that the decoding does not use.
- On the real file the comparison goes the other way: the crate decodes, packs again,
  and must find the checksums that the reader of llama.cpp computed on the payloads.
  The manifest is rebuilt in the same job.
- The small model has a different size in each place. Faults R15, R28 to R35 below
  exchange two tensors, two accessors or two dimensions: each fails on it.

## Deliberate faults in the Rust code

Each fault was put alone in a throwaway copy of the tree of `96c9b6e`, built in a
directory of its own, and `cargo test -p tacosgpu-core --lib --test weights` was run.
The copy without a fault passes before and after the series. 39 faults, and each makes a
test fail. The right column names the scenarios that fail; "unit" is the unit test of
the 1-bit view, which runs first and stops the run.

| Fault | Fails |
|---|---|
| R01 the payloads are not checked at reading | V03 |
| R02 every block asked gives block 0 | V01, V02, V03 |
| R03 a block past the last gives the last | V01 |
| R04 no payload is looked for before the values | V03 |
| R05 the values are checked before the payloads are looked for | V03 |
| R06 a cut tensor is named without its block | V03 |
| R07 a scale that is no number is accepted | V03 |
| R08 a gain that is no number is accepted | V03 |
| R09 a tensor that is no number is named without its block | V03 |
| R10 the blocks are walked before the tensors outside them | V03 |
| R11 the blocks are walked from the last | V03 |
| R12 the tensors of a block are walked from the last | V03 |
| R13 the last block is not walked | V03 |
| R14 the tensors outside the blocks are not walked | V03 |
| R15 rows and columns of a table exchanged | V01, V02, V03 |
| R16 every block gives the tensors of block 0 | V01, V02, V03 |
| R17 gains written into a row of any length | V03 |
| R18 gains written into a longer row | V03 |
| R19 gains written into a shorter row | V03 |
| R20 a row of another length is written before it is refused | V03 |
| R21 gains read high byte first | V01, V02, V03 |
| R22 an infinite gain is accepted | V03 |
| R23 a gain that is not a number is accepted | V03 |
| R24 the first gain is not checked | V03 |
| R25 the last gain is not checked | V03 |
| R26 gains counted in bytes | V01, V02, V03 |
| R27 gains said empty | V03 |
| R28 keys and values exchanged in the lookups | V01 |
| R29 gate and up exchanged in the lookups | V01 |
| R30 the gains of the attention and of the feed-forward exchanged in the lookups | V01, V02 |
| R31 the gains of queries and of keys exchanged in the lookups | V01, V02 |
| R32 the values asked give the keys | V01 |
| R33 the up table asked gives the gate | V01 |
| R34 the gains of keys asked give those of queries | V01, V02 |
| R35 the gains of the feed-forward asked give those of the attention | V01, V02 |
| R36 a row of a view over walked scales starts one block further | unit; V01, V02 and V03 in the first series |
| R37 a view over walked scales over bytes of any length | unit |
| R38 a view over walked scales walks them | unit |
| R39 a view over walked scales of one row less | unit |

A first series of 37 faults ran on the tree of `f374b3a`, with the scenarios alone. 35
failed. Two changed nothing, and the code changed for each:

- the bound of `block` taken one too far. No file reaches it: the lookups find nothing
  for a block past the last. The bound is removed (`620529b`), and R02 and R03 above are
  the faults of the function as it is now;
- R37. The length check is only given payloads whose length the reader has checked. It
  is kept, and the unit test holds it (`96c9b6e`).

## Faults in the second writing

Each fault was put alone in a throwaway copy of the scripts and of the fixtures of
`f374b3a`, and `scripts/tests/test_model_weights.py` was run under Python 3.12.16,
without any compiled file kept. The copy without a fault passes before and after the
series. 42 faults, each part of each control removed alone, and each makes the test
fail. S is the script that reads the file back, W the one that writes it.

| Fault | The case that stops the test |
|---|---|
| S01 no payload is looked for | the file cut in a gain: the reading of a short payload stops the test |
| S02 a payload that ends with the bytes given is cut | the whole file, which ends with its last payload |
| S03 a payload one byte short is whole | each of the 24 payloads cut by one byte, 26 cases |
| S04 the payloads are looked for one by one, each before its values | a faulty first table with the last payload cut |
| S05 an infinite gain is accepted | both infinities in each gain |
| S06 a gain that is not a number is accepted | both NaN in each gain |
| S07 the first gain is not checked | a value that is no number in the first gain |
| S08 the last gain is not checked | the same in the last gain |
| S09 the scale of the first block is not checked | a scale that is no number in the first block of each table |
| S10 the scale of the last block is not checked | the same in the last block |
| S11 an infinite scale is accepted | `7c00` and `fc00` in each table |
| S12 a scale over zero that is no number is accepted | `7c00` and `7e00` in each table |
| S13 a scale is called a gain | the text of each of the 192 refusals |
| S14 any count of decoded weights | a table one weight short, and one weight more |
| S15 the sign of a weight is not checked | the last weight, then the first, with the other sign |
| S16 only the first block of a table is checked | the last weight with the other sign, and one step away |
| S17 the last weight of a block is not checked | the same |
| S18 the first weight of a block is not checked | the first weight with the other sign |
| S19 a decoded table is not checked | the mirror gives the last table wrong in its last weight |
| S20 rows and columns of a table exchanged | the 24 lines of the views of the record |
| S21 two tensors may hold the same values | the values of the keys given as those of the values |
| S22 the lookup is not held against exact arithmetic | the mirror gives the lookup wrong in its last value |
| S23 the normalization is not held against exact arithmetic | the last normalization with the other sign, doubled, one value short |
| S24 another token is looked up | the `lookup` line of the record |
| S25 the gains of a head normalize one head only | the `norm` lines of the record |
| S26 the gains of keys normalize as many values as those of queries | the same |
| S27 the epsilon of the configuration is not used | the same |
| S28 the manifest does not go through the configuration | three manifests that the configuration refuses |
| S29 the manifest is opened twice | the manifest replaced once opened: 2 openings |
| S30 the comments of a record are compared | the committed record, with its comments |
| S31 a record is never found different | the record with its last line altered; each of the 60 lines altered in turn |
| S32 `--check` and `--write` together | both given, in both orders |
| S33 the record is opened a second time for the comparison | the record replaced once opened: 2 openings |
| S34 the record is read whole, whatever its length | a file of 256 MB under a memory limit of 96 MB |
| S35 a difference does not stop the check | the record with its last line altered |
| S36 the census counts the tables only | the `census` line of the record |
| W01 one seed for every tensor | two tensors hold the same values |
| W02 the length of a drawn payload is not checked | four draws of another length |
| W03 the payloads are not padded | the independent reader refuses the file: a payload that does not start at a multiple of 32 bytes |
| W04 the gains are stored high byte first | the fingerprints of the gains |
| W05 the blocks are written in the opposite order | the last name of the file |
| W06 the tensors outside the blocks are written last | the first name of the file |

Not a fault, and not counted: the script reads the record before it computes. Reading it
after gives the same answers, later.

## Values at the edges

A check must not refuse a right value, on either side.

| Value | The crate (V03) | The script (its test) |
|---|---|---|
| a scale `7bff`, `fbff` (the largest), `0000`, `8000` (both zeros), `0001`, `03ff`, `0400` (around the smallest normal half-float) | read, and each weight of its block given back as that scale or its opposite | read, alone and all at once, decoded and held to the word |
| a scale `7c00`, `fc00`, `7e00`, `ffff` | `TensorNotFinite`, in the last block and in the first of each table | refused, in the same places |
| a gain `7f7fffff`, `ff7fffff`, `00800000`, `00000001`, `00000000`, `80000000` | read and written into the row with that word | read with that word |
| a gain `7f800000`, `ff800000`, `7fc00000`, `7f800001` | `TensorNotFinite`, in the last value and in the first of each gain | refused, in the same places |
| the bytes end exactly with a payload | that tensor is whole; the next one of the table is named | the same |
| one byte less | `TensorTruncated` for that tensor | refused for that tensor |
| a row of 0, one less, one more than the gains | `InvalidLength`, the row untouched | not a case of the script: it has no row |
| block 2 of 2, and the largest number | nothing | not a case of the script |

## One measure of time

On the pinned file, with a throwaway test in a copy of the tree, in release mode, on two
cores at low priority, the file already read into memory, five rounds each:

| What | As committed | With a walk of the scales each time a table is asked |
|---|---|---|
| `ModelWeights::read` | 60.4 to 61.7 ms | 66.8 to 69.3 ms |
| the 28 blocks asked, 100 times, per time | 0.193 to 0.200 ms | 32.0 to 34.3 ms |

This is one machine and one run. It is the reason of `over_walked_scales`, and nothing
more is claimed from it.

## Limits of this evidence

- Nothing is computed with a table through its view, apart from the lookup of four
  tokens in the small model. These runs show which weights a view holds. They show
  nothing about a product, a block or a result of inference.
- One real file was read: the pinned one. The small model exists as a manifest and as
  seeds.
- The Python check of the normalization is a distance, 6 steps, as its page states. A
  result one step away would pass it. The Rust test and the script still give the same
  words.
- V04 packs a table again from scales over zero. The pinned file holds no other. A file
  with a negative scale would fail that test without being wrong.
- The 32-bit target was run under WASI with Node.js, not in a browser.
- The script and the crate were written by the same author from the same page. The
  checksums of the pinned file come from another program. A misreading of the format
  that both writings share would be seen on the real file, not on the small one.
- The local machine is one x86-64 virtual machine; ARM64 results come from the CI
  runners. The series of faults and the measure of time are one-time local runs.

## Review of pull request 22, `e351646` to `7c4ee4b`

The owner's review of [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22) and what was done are in the
[implementation record](02-implementation.md#review-of-pull-request-22). The correction is [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) into the
feature branch. This section holds what was run.

### Before the correction

The defect of the review, with the uncorrected script and 48 MiB of address space
(`ulimit -v 49152`):

```sh
python3 scripts/model_weights.py --manifest fixtures/bonsai-1.7b/reference_directory.tsv --write <new path>
```

`MemoryError` while the first table is drawn, exit code 1, no file: after 50 seconds
under Python 3.9.25 and 27 under 3.12.16.

The tests alone, `e351646`, on the uncorrected script: 9 problems, the same under Python
3.9.25 and 3.12.16 locally, and on both runners under 3.12.3 in
[run 51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578), where the two `test` jobs fail and the four others pass.

| Problem | Before |
|---|---|
| the ceiling of the script | none |
| the pinned model, 1,720,028,160 values | the file is started |
| two blocks and 2,687 tokens, 2,000,128 values | the file is started |
| one block and 5,250 tokens, 2,000,256 values | the file is started |
| the small manifest, a ceiling one value under its count | the file is started |
| the pinned manifest, a ceiling one value under its count | the file is started |
| `--write` for the pinned model with 48 MiB | `MemoryError` |
| `--check` for the pinned model with 48 MiB | `MemoryError` |
| `--write` over an existing record, with 48 MiB | `MemoryError` |

The cases that must be accepted passed on that commit: the small model, a model of
exactly 2,000,000 values recorded whole, and one of 128 values less.

### After the correction

`Core correctness` passed on `7c4ee4b`, the last commit that changes code or a test, on
the push ([51937247977](https://github.com/jeremienunez/tacosGPU/actions/runs/51937247977)) and on pull request 23 ([51937254079](https://github.com/jeremienunez/tacosGPU/actions/runs/51937254079)), six jobs each. It
had passed on `c593c3f` too ([51936559565](https://github.com/jeremienunez/tacosGPU/actions/runs/51936559565), [51936714668](https://github.com/jeremienunez/tacosGPU/actions/runs/51936714668)). The test of the script passes
on the x86-64 and ARM64 runners under Python 3.12.3: the limit of 48 MiB leaves room
there for the refusal.

Locally, on the tree of `7c4ee4b`, under Python 3.9.25 and 3.12.16:

| Command | Result |
|---|---|
| `python3 scripts/tests/test_model_weights.py` | passes: 12 models at the ceiling, under it and over it; one model at the ceiling recorded whole; 4 commands with 48 MiB refused with nothing written; and every earlier case |
| `python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv` | 60 lines identical |
| `check_bdd.py`, `check_oracle.py`, `check_icm.py`, `check_layout.py`, `tests/test_layout.py` | pass: 61 mapped tests, 12 planned, 73 in total; 121 code files within 200 lines |
| `git diff --check` | clean |

No Rust code changed: the Rust commands were not run again locally. CI ran them on the
three architectures and with Rust 1.81. The workflow of the real model does not read
this script and did not run.

### Deliberate faults in the corrected script

One at a time on a throwaway copy of `7c4ee4b`, under Python 3.12.16 without compiled
files, the clean copy run before and after each series: 17 faults, each makes the test
of the script fail.

| | Fault | The test reports |
|---|---|---|
| L01 | no ceiling | 10 problems; first, the pinned model is not refused |
| L02 | a model of exactly the ceiling is refused | 4 problems; first, the model of 2,000,000 values |
| L03 | a model one value over the ceiling is accepted | 2 problems: the ceiling one value under the small model, and under the pinned one |
| L04 | the ceiling is 2,000,001 | 9 problems; first, the constant |
| L05 | the ceiling is 2,000,128 | 9 problems; first, the constant |
| L06 | the ceiling is 1,999,999 | 11 problems; first, the constant |
| L07 | the gains are not counted | 4 problems; first, the model of 2,000,128 values |
| L08 | the first size of a tensor only | 10 problems; first, the pinned model |
| L09 | blocks of 128 are counted, not values | 4 problems; first, the model of 2,000,128 values |
| L10 | the last tensor is not counted | 4 problems; first, the model of 2,000,128 values |
| L11 | the first tensor is not counted | 6 problems; first, the model of 2,000,128 values |
| L12 | the ceiling holds each tensor alone, not their sum | 4 problems; first, the model of 2,000,128 values |
| L13 | the model is counted after its file is drawn | 10 problems; first, the pinned model: its file is started |
| L14 | the refusal is in other words | 10 problems; first, the words for the pinned model |
| L15 | the refusal states the count of the model, not the limit | 10 problems; first, the words for the pinned model |
| L16 | the record is opened for writing before the manifest is read | an earlier case stops the test: a manifest that the configuration refuses left a record |
| L17 | the record is opened for writing once the configuration is read, before the model is counted | 3 problems, of the new cases alone: a record written for the pinned model, an existing record emptied, a record written for the larger model |

L17 was added after L16: an earlier case already refused L16, so it did not show that
the new cases see a record written.

The first series, on `c593c3f`, was stopped after its first fault. With the ceiling
removed the test ended on a memory error of Python instead of listing its problems: a
fault of the test, corrected in `7c4ee4b`. The series above is the one run after it.

Not listed, since it changes nothing: the count placed after the lines that name the
seeds and before the file is built. Those lines draw nothing.

### One measure

On the development machine, two cores at low priority, one run each:

| | Python 3.9.25 | Python 3.12.16 |
|---|---|---|
| the pinned manifest with 48 MiB, before | `MemoryError` after 50 s | `MemoryError` after 27 s |
| the pinned manifest, after | refused in 1.1 s, 25 MiB at most | refused in 0.5 s, 28 MiB at most |
| least address space in which it is refused in words | 16 MiB | 32 MiB |
| the small model, no limit | 8.9 s, 56 MiB at most | 6.6 s, 58 MiB at most |
| the small model with 48 MiB | recorded | `MemoryError`; recorded with 64 MiB |
| a model of 2,000,000 values, no limit | 13 s, 73 MiB at most | 9.6 s, 74 MiB at most |
| a model of 2,000,000 values with 64 MiB | recorded; `MemoryError` with 56 MiB | `MemoryError` |
| the test of the script | 74 s | 62 s |

The memory "at most" is the largest resident size that the system reports for the run.

### Limits of this evidence

- The ceiling is a count of values. These runs do not show that an accepted model fits
  in a given memory: the table above shows that it does not fit in 48 MiB under one of
  the two Pythons. With too little memory the script ends on the memory error of
  Python, as before.
- The limit of 48 MiB is a limit of address space set on the script by the test. It was
  run on three machines and three versions of Python; another build of Python could
  need more room before the refusal.
- The series of faults ran under one Python. The measures are one run on one machine.
- The manifests with very large widths, heads and blocks were tried once by hand and
  are not cases of the test.

## Review of pull request 23, `8b13c68` to `6c25fec`

What the owner's review of [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) asked is in the
[implementation record](02-implementation.md#review-of-pull-request-23). This section holds what was run.

`Core correctness` passed on `6c25fec`, on the push ([51942567934](https://github.com/jeremienunez/tacosGPU/actions/runs/51942567934)) and on pull
request 23 ([51942572420](https://github.com/jeremienunez/tacosGPU/actions/runs/51942572420)), six jobs each. Locally, on the same tree, the test of the
script passes under Python 3.9.25 and 3.12.16, the record of the small model is found
again, and `check_icm.py`, `check_layout.py` and `git diff --check` pass.

Two faults in the script, one at a time on a throwaway copy of `6c25fec`, under Python
3.12.16 without compiled files, the clean copy passing before and after. Each was run
with the test of the tree and with the test as it was at `9276f5c`:

| Fault | The test of the tree | The test before the review |
|---|---|---|
| L18: a check that is refused empties the record that it checks | 2 problems: the case of the review, and the case of a manifest far too long; the committed record untouched | the committed record of the copy is emptied; the test ends on a later assertion, with no word about a record |
| L19: a check refused by the ceiling empties the record that it checks | 1 problem: the case of the review alone; the committed record untouched | the committed record of the copy is emptied; the test ends on the same later assertion |

The most tokens for a width, by hand, with 48 MiB:

| Embedding width | Tokens | Answer |
|---|---|---|
| 256 | 2^55 − 1 | refused by the ceiling |
| 256 | 2^55 | refused by the configuration: `element count exceeds int64` |
| 128 | 2^56 − 1 | refused by the ceiling |
| 128 | 2^56 | refused by the configuration: `element count exceeds int64` |

The width of 128 is not a case of the test: its manifests were written once by hand.
The two faults ran under one Python.

## After the merge of the correction, 2026-12-26

[Pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) was merged into the feature branch as `3f03fc1` at 11:50 UTC, on the
owner's word, once the three things of his review were done. Its tree is the tree of
`afef092`, the head that had been checked. The validations of pull request 22 were run
again on `3f03fc1`:

| Check | Result |
|---|---|
| "Core correctness", push [51943614020](https://github.com/jeremienunez/tacosGPU/actions/runs/51943614020) and pull request [51943617604](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617604) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)`, Python 3.12.3 | 65 tests pass on each, V01 to V03 among them; the record of the small weights is found again, 60 lines; the test of the script passes with the cases of both reviews, the pinned manifest refused under 48 MiB among them |
| `wasm-test`, `minimum-rust` | 64 tests pass as `wasm32-wasip1` under Node.js and 65 with Rust 1.81.0, V01 to V03 among them |
| `lint`, `wasm-check` | passed |
| "Real model import", [51943617578](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617578) | V04, R05, M08 and G01 pass on the real file on x86-64 and on native ARM64, each after failing when asked to run without it |
| local, one run on two cores at the lowest priority: 52 commands | all passed; the scripts find their 137, 268, 54, 11, twice 38 and 60 lines under Python 3.9.25 and 3.12.16; the test of the script of the weights passes under both, in 91 and 66 seconds; 65 tests on x86-64 and with Rust 1.81.0, 64 as WASM32, 4 ignored; V04, R05, M08 and G01 pass on the real file, and V04 and R05 fail without it; formatting, Clippy, the release build and the release tests pass |

The owner merged the feature into `main` as `3a43ec7` at 12:29 UTC. The tree of `main`
is the tree of `3f03fc1`. "Core correctness" passed on it with its six jobs,
[run 51947846318](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846318), and "Real model import" on both architectures, [run 51947846316](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846316).

The local run was made once.
