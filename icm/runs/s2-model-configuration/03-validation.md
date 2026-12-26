# TG-005 validation — the configuration of a model, read from its file

Tested revision, 2026-12-25, branch `feature/tg-005-model-configuration`: `8d81e36`, the
last commit that changes code, tests, workflows or pages. On GitHub runners and on one
local machine. The records of the run were committed after it and change none of these.

## CI on native runners

`Core correctness` passed for `8d81e36` with rustc 1.100.1 and Python 3.12.3:
[run 51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369) on the push and [run 51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727) on the pull request, six jobs each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the script reproduces the 38 lines of both records, and its test passes: 285 incoherent manifests, 3 other models, 40 altered records and 2 overlong files refused, 8 values at an edge written, 7 wrong words of the two plans refused by their exact checks; the oracles of TG-004 still match their 137, 268 and 54 lines and the memory figures their 11; registry (57 mapped, 12 future, 69), layout (115 files), ICM; R01 to R04 pass, R05 is ignored; 59 core tests, 1 benchmark test and 1 doctest pass, 3 are ignored; release build; both benchmark smoke tests |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The script, in Python on ARM64, writes the same 38 lines of both records; the Rust tests find them |
| `wasm-test` | the four tests of `tests/configuration.rs` pass as `wasm32-wasip1` under Node.js 22.23.5, with the 55 other core tests. On that 32-bit target R03 requires `SizeOverflow` for a row of heads of 2^32 values |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, R01 to R04 included |

`Real model import` passed for `8d81e36` on x86-64 and on native ARM64, with Python
3.12.16: [run 51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743). On each runner, in this order:

| Step | Result |
|---|---|
| the reference reader rebuilds the manifest of the pinned file | 348 lines identical |
| G01 without the file, then on it | fails, then passes |
| the memory figures from that manifest; M08 without the file, then on it | 11 lines identical; fails, then passes |
| the configuration from that manifest | 38 lines identical |
| R05 without the file | fails |
| R05 on the directory of the pinned file | passes: the 10 lines of the record, 32 pairs and 310 tensors, read up to byte 5,945,120 |

## Local environment

Linux 6.12 x86-64, commands pinned to 2 cores at low priority. rustc and cargo 1.95.0,
rustc 1.81.0 for the declared minimum version, Python 3.9.25 and 3.12.16, Node.js
26.15.1 for the WASI runner. Offline, locked dependencies.

## Local results, on the tree of `8d81e36`

One run of 41 commands. 40 passed; `check_icm.py` found the link from the draft of the
implementation record to this file, which did not exist yet, and passes on the commit
that adds both.

| Command | Result |
|---|---|
| `python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv` | 38 lines identical, under Python 3.9.25 and 3.12.16 |
| the same with `--manifest fixtures/configuration/small_manifest.tsv --check fixtures/configuration/small_model.tsv` | 38 lines identical, under both |
| `python3 scripts/tests/test_model_configuration.py` | passed under both, with the counts of the CI run |
| `python3 scripts/model_memory.py --check …`, `tests/test_model_memory.py` | 11 lines identical; passed, under both |
| the oracles of the operators, of the positions and of the attention, `--check`, and their tests | 137, 268 and 54 lines, with the largest distances of their slices; passed, under both |
| `python3 scripts/check_bdd.py` | 57 mapped Rust tests, 12 future scenarios, 69 total |
| `python3 scripts/check_oracle.py`, `check_layout.py`, `tests/test_layout.py` | passed; 115 code files within 200 lines |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning, both crates checked again after their sources were touched |
| `cargo test --workspace --locked --offline` | 7 + 17 + 4 + 9 + 4 + 9 + 9 tests, 1 benchmark test and 1 doctest passed; 3 ignored (G01, M08 and R05 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | the same 59 core tests passed, the 4 of the configuration included |
| `cargo build --workspace --release --locked --offline` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |
| R05 without the file, `cargo test --release … --test model_configuration -- --ignored` | fails: "set TACOSGPU_BONSAI_GGUF" |
| R05, M08 and G01 on the pinned file of 248,302,272 bytes | each passes |

The four tests of `tests/configuration.rs` are `bdd_r01_small_model_configuration`,
`bdd_r02_pinned_figures`, `bdd_r03_keys_refused` and `bdd_r04_tensors_refused`.

## Two writings, one result

The crate and the Python script each hold a table of the 13 sorts of tensors and each
read the keys. Both were written from the pinned source of the reference runtime and
from the [configuration page](../../../docs/CONFIGURATION.md); neither reads the other.

- The script wrote the 38 lines of the pinned model before any Rust code, under both
  Pythons, as the [scope](01-scope.md) records. The five fingerprints of its tables are those
  that the fixture of the positions already held for the plan of the pinned model.
- The Rust tests build a directory from the 28 lines of keys and tensors of a record
  and must find its 10 other lines: figures, epsilon, attention, positions, five tables,
  census. They do, for the small model (R01) and for the pinned one (R02).
- On the real file (R05) the crate finds the same 10 lines from a directory that it
  parses itself, and the manifest that the script read is the one that the reader of
  llama.cpp writes from the same file, rebuilt in the same job.
- The pinned model has 2048 in four places. The small model has a different size in
  each: the faults S01, S06, P52 and P54 below pass on the pinned figures and fail on
  the small ones.

## Deliberate faults in the Rust code

Each fault was put alone in a throwaway copy of the tree, built in a directory of its
own, and `cargo test -p tacosgpu-core --test configuration` was run. The copy without a
fault passes before and after the series. 67 faults: K in the keys, C in the reading of
a configuration, D in the figures of the memory plan, T in the census, S in the table of
sorts. The right column names the scenarios that fail.

| Fault | Fails |
|---|---|
| K01 epsilon: infinity accepted | R03 |
| K02 epsilon: negative accepted | R03 |
| K03 scaling: any text accepted | R03 |
| K04 scaling: any type accepted | R03 |
| K05 scaling: absence accepted | R03 |
| K06 order: heads read before feed-forward | R03 |
| K07 order: epsilon judged after the base is read | R03 |
| K08 order: factor read before the type of extension | R03 |
| K09 order: original context read before the factor | R03 |
| K10 unread key of the qwen3 family accepted | R03 |
| K11 key of the prism family accepted | R03 |
| K12 family without its dot: qwen3 | R01 |
| K13 family without its dot: prism | R01 |
| K14 unknown key: place always 0 | R03 |
| K15 a count of zero accepted | R03 |
| K16 a float key given as a whole number accepted | R03 |
| K17 a float key given in 64 bits accepted | R03 |
| K18 a count given in 64 bits accepted | R03 |
| K19 a key of the list of read keys forgotten: the factor | R01, R02, R03, R04 |
| C01 unread keys not looked for | R03 |
| C02 lengths of keys and values not compared | R03 |
| C03 order: unread keys after the two lengths | R03 |
| C04 lengths: the two keys named in the other order | R03 |
| C05 heads: another pair of keys named | R03 |
| C06 heads of queries and of keys taken for each other | R01, R02, R03, R04 |
| C07 a wrong base named as the factor | R03 |
| C08 a wrong factor named as the base | R03 |
| C09 an odd head named as the length of values | R03 |
| C10 tensors not checked | R03, R04 |
| C11 feed-forward taken for the width | R01, R02, R03, R04 |
| C12 too long a row of heads reported as keys that disagree | R03 as 32-bit WebAssembly; nothing on 64 bits, as the scenario says |
| D01 order: value length read before key length | R03 |
| D02 order: context read before the tokens | R03 |
| T01 tensors outside the blocks not checked | R04 |
| T02 last tensor of a block not checked | R04 |
| T03 only the first block checked | R04 |
| T04 storage not checked | R04 |
| T05 dimensions not checked | R03, R04 |
| T06 order: dimensions before storage | R04 |
| T07 unread tensors accepted | R04 |
| T08 unknown tensor: place always 0 | R04 |
| T09 a block past the last accepted | R04 |
| T10 a zero in front of a block number accepted | R04 |
| T11 a sign in front of a block number accepted | R04 |
| T12 any tensor name accepted in a block | R04 |
| T13 a name that starts like a tensor outside the blocks accepted | R04 |
| T14 block 0 not accepted as written | R01, R02, R03, R04 |
| T15 absent and stored otherwise taken for each other | R04 |
| T16 a refusal that names the block before | R04 |
| S01 queries as wide as the model | R01, R03, R04 |
| S02 keys as long as queries | R01, R02, R03, R04 |
| S03 values as long as queries | R01, R02, R03, R04 |
| S04 gains of queries as long as the width | R01, R02, R03, R04 |
| S05 gains of keys as long as a row of keys | R01, R02, R03, R04 |
| S06 output of the attention: dimensions swapped | R01, R03, R04 |
| S07 gate as wide as the model | R01, R02, R03, R04 |
| S08 up: dimensions swapped | R01, R02, R03, R04 |
| S09 down: dimensions swapped | R01, R02, R03, R04 |
| S10 tokens: dimensions swapped | R01, R02, R03, R04 |
| S11 last gains as long as a head | R01, R02, R03, R04 |
| S12 gains read as 16-bit floats | R01, R02, R03, R04 |
| S13 tables read as 32-bit floats | R01, R02, R03, R04 |
| S14 gains of two dimensions | R01, R02, R03, R04 |
| S15 order of a block: values before keys | R04 |
| S16 order of a block: the two gains of heads swapped | R04 |
| S17 first gains of a block as long as a head | R01, R02, R03, R04 |
| S18 gains before the feed-forward as long as it | R01, R02, R03, R04 |

66 faults make at least one scenario fail on a 64-bit machine. C12 does not, and must
not: with 65,536 heads of 65,536 values a 64-bit machine counts the row and refuses the
file on its tensors, which is what R03 requires there. The same fault was run as
`wasm32-wasip1`: R03 stops on `left: Err(KeysDisagree(…))`, `right: Err(SizeOverflow)`.
The copy without a fault passes its four tests on that target.

After two later changes to the census, a part removed and a comment, the faults T09 to
T14 were run again on the final code, with the same results.

## Faults in the second writing

Each fault was put alone in a throwaway copy of the scripts and of the fixtures, and
`python3 scripts/tests/test_model_configuration.py` was run under Python 3.9.25, without
any compiled file kept. The copies without a fault pass before and after the series. 53
faults: each part of each control removed alone.

| Fault | The case that stops the test |
|---|---|
| P01 architecture not checked | an architecture with another checksum |
| P02 an absent count not named | the manifest without the count of blocks |
| P03 a count of another type accepted | the count of blocks as `UINT64` |
| P04 a count of more than 10 digits accepted | `00000000128` |
| P05 a count of zero accepted | `0` |
| P06 a count of 2^32 accepted | `4294967296` |
| P07 an absent float not named | the manifest without the epsilon |
| P08 a float of another type accepted | the epsilon as `FLOAT64` |
| P09 a float of 7 digits accepted | `358637b` |
| P10 a float of 9 digits accepted | `358637bd0` |
| P11 absent tokens not named | the manifest without the tokens |
| P12 tokens that are not a list accepted | the tokens as `STRING` |
| P13 a list that is not of texts accepted | a list of `INT32` |
| P14 an empty list of tokens not named | a list of no text |
| P15 an absent extension not named | the manifest without the kind of extension |
| P16 an extension that is not a text not named | the kind of extension as `UINT32` |
| P17 any extension accepted | a text of 4 bytes with another checksum |
| P18 unread key of the `qwen3.` family accepted | `qwen3.rope.dimension_count` added |
| P19 key of the `prism.` family accepted | `prism.hadamard.version` added |
| P20 the length of a text not compared | the checksum of `yarn` on a text of 6 bytes |
| P21 the checksum of a text not compared | an architecture of 5 bytes with another checksum |
| P22 an infinite epsilon accepted | `7f800000` |
| P23 a negative epsilon accepted | `b58637bd` |
| P24 lengths of keys and values not compared | values of 64 for keys of 128 |
| P25 heads that do not divide not named | 12 heads of queries on 8 |
| P26 an odd head not named | keys and values of 127 |
| P27 an infinite base not named | `7f800000` |
| P28 a base of 1 or less not named | `3f800000` |
| P29 the scale not required from its exact check | a scale one word up is written |
| P30 a table not required from its exact check | a table with its last entry one word up is written |
| P31 `--check`: lines not compared | the record of the small model accepted for the pinned manifest |
| P32 `--check`: numbers of lines not compared | a record of 37 lines accepted |
| P33 `--check`: the record read without bound | a file of 256 MiB read past the 96 MiB that the test allows |
| P34 neither `--write` nor `--check` required | a run without argument accepted |
| P35 a refusal of the factor not named | a factor of `3f7fffff` |
| P36 `--write` and `--check` accepted together | a run with both accepted |
| P40 an absent tensor not named | the table of tokens under another name |
| P41 storage not checked | the table of tokens as `F32` |
| P42 dimensions not checked | a table of tokens of 2176 × 151669 |
| P43 tensors outside the blocks not checked | the table of tokens under another name |
| P44 only the first block checked | the first gains of block 27 under another name |
| P45 last tensor of a block not checked | `blk.0.ffn_down.weight` under another name |
| P46 unread tensors accepted | `output.weight` added |
| P47 a zero in front of a block number accepted | `blk.00.attn_q.weight` added |
| P48 a block number of any length | nothing: see below |
| P49 a block past the last accepted | `blk.28.attn_q.weight` added |
| P50 any tensor name accepted in a block | `blk.0.attn_q.bias` added |
| P51 a name that only ends like a tensor of a block accepted | `xblk.0.attn_norm.weight` added |
| P52 queries as wide as the model | the record of the small model is not reproduced; the pinned one is |
| P53 keys as long as queries | the record of the pinned model is not reproduced |
| P54 output of the attention: dimensions swapped | the record of the small model is not reproduced; the pinned one is |
| P55 down: dimensions swapped | the record of the pinned model is not reproduced |
| P56 gains of queries as long as the width | the record of the pinned model is not reproduced |

52 faults make the test fail, each on the case that is aimed at it.

P48 changes nothing and is shown so. The script reads a block number of at most 10
digits; with any number of digits its test still passes. A number of more than 10
digits is over 2^32, a count of blocks is under it, and the comparison with the count of
blocks refuses the tensor: the test holds `blk.18446744073709551616.attn_k.weight`,
20 digits, for that. The bound is kept as a second guard.

A first run of this series was wrong in places and is not counted. Python had kept the
compiled form of a faulty file when the file was put back within the same second with
the same size, and the next run read the earlier fault: the copy without a fault failed,
which showed it. The 53 faults were run again from the start with no compiled file
kept.

## Values at the edges

A check must not refuse a right value.

| Value | The crate (R03) | The script (its test) |
|---|---|---|
| epsilon `00000000`, `80000000` (negative zero), `00000001`, `7f7fffff` | read, and accepted by the normalization | a record is written, with that word |
| epsilon `80000001`, `b58637bd`, both infinities, a NaN | `InvalidKey`, and refused by the normalization | refused |
| base `3f800000` (1), `3f000000`, 0, a negative, infinity, a NaN | `InvalidKey` | refused |
| base `3f800001`, the float after 1 | read | **refused**: see below |
| base `3f800100`, `7f7fffff` | read: see the cross-check below | a record is written |
| factor `3f7fffff`, 0, a negative, infinity, a NaN, the three largest floats | `InvalidKey` | refused |
| factor `3f800000` (1), `7f7ffffc` | read | a record is written |

One difference, and it is stated: with an extension, a base so close to 1 that the pairs
where the speed changes are counted in millions is refused by the exact check of the
plan of the positions, a [limit of that oracle](../../../docs/POSITIONS.md#limits) since its slice. The crate reads
such a file. For `3f800001` and the pinned figures the script stops on "plan: pairs
(1990341888.0, 127.0), exact (1990341853, 127)", and so for `3f800002` and `3f800010`;
`3f800100` is written. No line is written for a base that the oracle cannot hold.

**The two writings compared at the edges.** The eight accepted values of the table were
each put in the manifest of the pinned model and in the one of the small model, and the
script wrote the 16 records. A throwaway Rust test, in a copy of the tree, built the
directory of each record and read its configuration: it finds the 10 lines of each of
the 16, the 80 tables among them. This was run once and is not a test of the
repository.

## Limits of this evidence

- Nothing is computed with a configuration yet. These runs show that the figures and
  the plans are those of the file and that the file holds the tensors of a dense Qwen3.
  They show nothing about its weights or about a result of inference.
- One real file was read: the pinned one. The small model exists only as its manifest.
- The 32-bit target was run under WASI with Node.js, not in a browser.
- The script and the crate were written by the same author from the same reading of the
  reference source. The manifest of the pinned file comes from another program, and the
  figures of the small model were chosen by hand; a misreading of the reference source
  that both writings share would not be seen here. The comparison with the reference
  runtime on the real model is TG-006.
- The local machine is one x86-64 virtual machine; ARM64 results come from the CI
  runners.

## Review of pull request 20, `088e448` to `1647433`

The owner's review of `cc9b39f` named one P2 and three P3 in the Python validation, and
two optional remarks on speed. Each defect was reproduced first, on the tree of that
commit.

**Reproduced.** The manifest of the small model, altered where the review says:

| Alteration | What the script of `cc9b39f` answered |
|---|---|
| a feed-forward of 513 values, the six tables that hold it following | `Configuration written: 38 lines.` |
| 0 bytes for the table of tokens | `Configuration reproduced: 38 lines identical.` |
| 11 blocks for the table of tokens | the same |
| `STRING:5` for the list of tokens | the same |
| `STRING:5:0:00000000` for the list of tokens | the same |
| the table of tokens declared `F32`, a field `kind=Q1_0` after it | the same |

The memory script reads a manifest with the same parser. On the manifest of the pinned
model, under Python 3.9.25 and 3.12.16, its last tensor declared `F32` with `kind=Q1_0`
after it gave `Memory figures reproduced: 11 lines identical.`, and so did a second
`kind=` or a second `dims=`; a second `bytes=` stopped the script on an error of Python.

**Tests first.** Three commits hold tests alone. Each was pushed as the head of the
branch, and each run failed on both Linux runners, Python 3.12.3, while `lint`,
`wasm-check`, `wasm-test` and `minimum-rust` passed.

| Commit | Run | Where it failed |
|---|---|---|
| `088e448`, the cases of the review | [51822607158](https://github.com/jeremienunez/tacosGPU/actions/runs/51822607158) | the test of the configuration script: "258 problems" |
| `9613bbb`, the type given twice | [51822665402](https://github.com/jeremienunez/tacosGPU/actions/runs/51822665402) | the test of the memory script, which comes first in the job: the figures of a tensor declared `F32` with `kind=Q1_0` are reproduced |
| `a59283c`, the header line | [51826892860](https://github.com/jeremienunez/tacosGPU/actions/runs/51826892860) | the test of the configuration script: "31 problems" |

The test of the configuration collects its problems and fails once, so one run shows
them all. The 258 of the first run: 216 models with one row off a multiple of 128, each
accepted; 21 wrong sizes of a tensor; 13 wrong lists of tokens; 5 fields that give the
type, the size or the dimensions again; the feed-forward of 513 values and its record;
a table of 2^63 values. The third run is on a tree that holds every earlier correction:
its 31 problems are the 31 cases of the header line, each answered by
`Configuration reproduced: 38 lines identical.`

Locally, the test of the configuration script under Python 3.9.25:

| Tree | Result |
|---|---|
| `088e448`, tests alone | 258 problems |
| `2901c47`, the sizes required | 19 problems: 13 lists of tokens, 5 fields given again, and one that the test made itself |
| `b3d4dcf`, the three corrections of the review | passes |
| `a59283c`, the tests of the header line | 31 problems |
| `86da647`, the header line compared | passes |

The 19th problem was a fault of the test of `088e448`: it reported a record for the
feed-forward of 513 values because an earlier part of the test had left one. `e9c1517`
removes that record first. Before `612203e`, a line `blocks=11 blocks=10` gave the 38
lines of one script and the 11 lines of the other.

**The 216 models of the review.** Six widths from 128 to 2048, six feed-forwards from
128 to 8192 and six shapes of heads. The test writes the manifest of each from its
figures, apart from the script.

| | `cc9b39f` | corrected |
|---|---|---|
| the 216 models, rows of whole blocks: accepted | 216 | 216 |
| the same with one row off a multiple of 128, every size following: refused | 0 | 216 |

The row that is moved is the width, the feed-forward and the queries in turn, 72 models
each, by 1, 64 or 127 values for the first two and by 2 values of a head for the third.
Each refusal names the first table with such a row: the table of tokens, `ffn_down` of
block 0, `attn_output` of block 0.

**Faults in the corrected scripts.** Each part of each new control was removed or
changed alone in a throwaway copy of the tree of `036b5cc`, with Python 3.12.16 and no
compiled file kept, and both tests were run: 41 faults. The copies without a fault pass
both tests before and after each series. The test of the configuration collects its
problems, so the count is given with the first one.

| Fault | What the test of the configuration reports |
|---|---|
| S01 the count of values not bounded | 1 problem: a table of 2^63 values is read |
| S02 2^63 values accepted | the same |
| S03 the rows of a 1-bit table not checked | 218 problems: the feed-forward of 513 values is written, the 216 models with a row off are read |
| S04 the values of a table, not its rows, a multiple of 128 | 158 problems, the feed-forward of 513 values first |
| S05 the last dimension, not the row, a multiple of 128 | the record of the pinned model is no longer found: the first assertion of the test |
| S06 the blocks not checked | 9 problems, 11 blocks for 10 first |
| S07 the blocks compared as numbers | 3 problems, `blocks=010` first |
| S08 the bytes not checked | 15 problems, 0 bytes for the table of tokens first |
| S09 the bytes of the tables not checked | 9 problems, the same first |
| S10 the bytes of the gains not checked | 6 problems, 0 bytes for the gains of the last normalization first |
| S11 16 bytes for a block | the record of the pinned model is no longer found |
| S12 2 bytes for a value of a gain | the same |
| S13 the blocks counted on the row alone | the same |
| T01 any number of fields in the list of tokens | 3 problems, `STRING:5` first: an error of Python |
| T02 four fields or more | 1 problem: five fields are read |
| T03 the size of the list read as any number | 2 problems: an empty size and `-1` are named otherwise |
| T04 the checksum not checked | 6 problems, an empty checksum first |
| T05 a checksum of any length | 2 problems, 7 digits first |
| T06 a checksum in capitals | 1 problem: `0000000A` is read |
| T07 the bytes of the texts not compared with their number | 2 problems: 0 bytes and 39 bytes for five texts are read |
| T08 exactly 8 bytes for each text refused | 1 problem: the list of five empty texts, 40 bytes, is refused |
| T09 4 bytes for each text | 1 problem: 39 bytes are read |
| T10 tokens that are not a list accepted | the case of the slice: the tokens as a text |
| T11 a list that is not of texts accepted | the case of the slice: a list of `INT32` |
| L01 no limit on a head | 4 problems: the four long heads are read |
| L02 a head of 258 values accepted | 1 problem: a head of 258 values is read |
| L03 a head of 256 values refused | 1 problem: the head at the limit is refused |
| D01 a second type accepted | 3 problems, and the test of the memory script fails |
| D02 a second size accepted | 1 problem, and the test of the memory script fails |
| D03 second dimensions accepted | 1 problem, and the test of the memory script fails |
| D04 a field after the sixth given twice accepted | 4 problems, and the test of the memory script fails |
| H01 the header line not compared | 31 problems: every case of the header line |
| H02 any number of header lines | 4 problems: the four manifests of two header lines |
| H03 one header line or more | the same 4 |
| H04 a field of the header given twice accepted | 5 problems |
| H05 the version not compared | 5 problems: four wrong versions, and the field left out |
| H06 the pairs not counted | 8 problems, among them the one more pair that the header does not count |
| H07 the tensors not counted | 5 problems |
| H08 the bytes of the tensors not added up | 4 problems |
| H09 the counts compared as numbers | 3 problems: `03`, `017` and `+17` are read |
| H10 a count that the header does not give accepted | 3 problems: the version, the pairs and the tensors left out |

The 41 faults make the test of the configuration fail, and the four of the shared
parser the test of the memory script too. None was left uncaught.

One thing was seen in this series and corrected. Once the header line was compared with
the lines, a size wrong alone was refused twice: by the census, which names the tensor,
and by the bytes that no longer add up. With S08 to S10 the test still failed, but only
on the name of the refusal. `8bd2eb1` adds three cases where the header follows the
wrong size, in the first, the second and the last tensor read: there the census alone
refuses. S08 to S10 were run again on the tree of `8bd2eb1`, and their counts above are
those: with the bytes not checked the three cases give
`Configuration reproduced: 38 lines identical.` L01 to L03 were run again on the tree of
`1647433`, where the test reports each long head, and their lines above are those.

**Faults in the Rust code.** Nine faults, one at a time on a throwaway copy of the tree
of `036b5cc` with its own build folder, judged by
`cargo test --locked --offline -p tacosgpu-core --test configuration`. The copy without a
fault passes its four tests before and after.

| Fault | The scenario that fails |
|---|---|
| X01 the first unread key by name, not the first of the file | R03, on the first case that `aef53f5` adds and on no earlier one |
| X02 the last unread key of the file | R03, on the two unread keys that it already held |
| X03 the place counted among the names in order | R03, on the 17 unread keys |
| X04 the place counted from one | R03, on the 17 unread keys |
| X05 an unread key of the `prism.` family accepted | R03 |
| X06 an unread key of the `qwen3.` family accepted | R03 |
| X07 a key that is read refused | R01, R02, R03 and R04 |
| X08 an unread key found and not refused | R03 |
| X09 the reader accepts a row of a 1-bit table that is not whole blocks | R04, on the cases that `8e01ccc` adds |

Two earlier runs of the faults in the scripts were stopped before their end and are not
counted: one after nine faults, when the header line was added, and one after one
fault, to run the series in two halves on two copies. The 41 faults above were all run
on the tree of `036b5cc`.

**The search for an unread key, measured.** A throwaway test in a copy of the tree, with
its own build folder: the directory of the real pinned file, release build, one x86-64
virtual machine, the best of 50 turns.

| Step | Before | After `3095c37` |
|---|---|---|
| the reader parses the directory | 17.6 ms | the same code |
| a walk of every pair with its value | 17.3 ms | no longer made |
| the lookup of the list of tokens | 8.4 ms | 9.1 ms, the same code |
| the whole configuration, once the directory is parsed | 24.4 ms | 9.4 ms |

On the hosted runners, the test R05 as a whole reads the directory from the file, parses
it, reads the configuration and compares it. It is reported at 0.02 s on native ARM64
and 0.03 s on x86-64 before the change ([run 51817686156](https://github.com/jeremienunez/tacosGPU/actions/runs/51817686156)) and after it
([run 51827676520](https://github.com/jeremienunez/tacosGPU/actions/runs/51827676520)): a figure of two digits does not show the change.
**Nothing was measured on a phone or on an ARM board**, which the remark asks for: none
is at hand.

**The limit of the script, measured.** The whole script on a model of one head, Python
3.9.25, one x86-64 virtual machine at the lowest priority:

| Values in a head | 128 | 256 | 384 | 512 | 768 | 1024 |
|---|---|---|---|---|---|---|
| seconds | 1.0 | 3.8 | 10.4 | 23.0 | 63.8 | 142.1 |

The review gives 10.3 seconds for 1024 values on its machine, and over 120 seconds for
4096. With the limit, heads of 258 and of 4096 values are refused in 0.0 s, measured to
a tenth of a second, and a head of 256 values is written.

Where the time goes, measured afterwards on the same machine:

| Values in a head | keys, plans and census | the five tables written | the five tables checked |
|---|---|---|---|
| 256 | 0.00 s | 0.03 s | 3.83 s |
| 512 | 0.00 s | 0.06 s | 21.90 s |

The time is in the exact checks of the tables. With the limit taken away, the keys, the
plans, the census and the header of each of the four long heads of the test, up to 4096
values, take under a hundredth of a second. This showed a wrong reason of mine:
`5ff5983` had made the test stop at the first long head that is not refused, on the
belief that their plans take minutes. `1647433` takes it back, and the test reports
each head again.

**Local results, on the tree of `036b5cc`.** One run of the 41 commands of the slice, on
one core at the lowest priority, the Python ones under Python 3.9.25 and 3.12.16. 40
passed. `git diff --check` stopped on a blank line at the end of a gate that was being
written during the run: a record, not the tested tree. It passes since.

- Both records are found again, 38 lines each, under both Pythons. The test of the
  configuration script passes under both, in 117 and 71 seconds, and the test of the
  memory script under both.
- The earlier oracles find their 137, 268 and 54 lines, and the memory plan its 11,
  under both Pythons; their tests pass.
- Formatting and Clippy on both crates; 61 tests on x86-64 and with Rust 1.81.0, 60 as
  WASM32 under Node.js; the release build and both benchmark smoke runs.
- R05 passes on the real file and fails when asked to run without it; M08 and G01 pass
  on the real file.

`8bd2eb1` and `1647433` came after that run. They change the test of the configuration
script and nothing else: three cases more, and the loop of the long heads as `860a1b9`
wrote it. On the tree of `1647433` that test passes under Python 3.9.25, and under
Python 3.12.16 in the copy without a fault of the last series.

**CI on the corrected tree.** At `036b5cc`, "Core correctness" passed with its six jobs
on the push ([51827562543](https://github.com/jeremienunez/tacosGPU/actions/runs/51827562543)) and on the pull request ([51827676475](https://github.com/jeremienunez/tacosGPU/actions/runs/51827676475)): R01 to R04
with their new cases on x86-64, on native ARM64, as WASM32 under Node.js and with Rust
1.81; both records written again, and both tests of the scripts, on both Linux runners.
"Real model import" passed on both architectures ([51827676520](https://github.com/jeremienunez/tacosGPU/actions/runs/51827676520)): R05, M08 and G01
on the real file, each failing first when asked to run without it. At `8bd2eb1`, with
the three more cases of the test, the same three passed again: [51832659726](https://github.com/jeremienunez/tacosGPU/actions/runs/51832659726),
[51832664490](https://github.com/jeremienunez/tacosGPU/actions/runs/51832664490) and [51832664474](https://github.com/jeremienunez/tacosGPU/actions/runs/51832664474). At `1647433`, the last commit that changes a
test: [51833421751](https://github.com/jeremienunez/tacosGPU/actions/runs/51833421751), [51833426965](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426965) and [51833426918](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426918).

**Limits of this part.** The faults, the times and the probe are one-time local runs on
copies: CI holds the cases that they produced, not the series. The times are those of
one virtual machine. The 216 models are manifests that the test writes: no file stands
behind them, and the reader of the engine was given three such models in R04, not 216.
As before: no weight is read, nothing is computed with a configuration, and nothing is
shown of the reference runtime, of speed on a device or of a browser.

## Review of pull request 21, `822487c` to `04c00b7`

The owner's review of [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21), 2026-12-25: the script opened the manifest twice.

**Reproduced.** At `efcd4f3`, under Python 3.9.25 and 3.12.16, with a throwaway program
that replaces the manifest as soon as the script has opened it:

| Manifest | Answer of the script |
|---|---|
| the small manifest with `version=2`, alone | `header: version is not 3` |
| the small manifest with 1,020 bytes for `output_norm.weight`, a gain of 256 values, alone | `output_norm.weight: invalid byte count` |
| the first, replaced by the second once opened | the 38 lines of the small model; the file opened twice |

With `0ff0011` the same program gets `header: version is not 3` and one opening.

**Test first.** `822487c` holds the test alone and was pushed as the head of the branch.
"Core correctness" failed on x86-64 and on native ARM64, Python 3.12.3, at the test of
the configuration script, on the push ([51849199203](https://github.com/jeremienunez/tacosGPU/actions/runs/51849199203)) and on the pull request
([51849203331](https://github.com/jeremienunez/tacosGPU/actions/runs/51849203331)): `2 problems`. The replaced manifest and the small manifest as it is
were each opened twice, and the replaced one answered with the record of the small
model. `lint`, `wasm-check`, `wasm-test` and `minimum-rust` passed in both runs.

**Faults in the correction.** Four faults, one at a time on a throwaway copy of the tree
of `04c00b7`, compiled files removed before each run, Python 3.9.25:

| Fault | Test of the configuration script |
|---|---|
| M01 the header line read again from the file, as before the correction | 2 problems: the replaced manifest and the small one opened twice, the replaced one answered with the record of the small model |
| M02 the parser reads the file whatever lines it is given | 3 problems: each manifest opened twice; the replaced one refused for the gain of its second version, the empty one for a header line that the first reading did not have |
| M03 the script gives no lines to the parser | the same 3 problems |
| M04 the parser reads the file again when it is given no line | 1 problem: the empty file opened twice, refused for a header line and not as an empty file |

The copy without a fault passes the tests of both scripts before and after. The test of
the memory script passes with each fault: that script gives no lines to the parser.
M04 is seen by the case of `04c00b7` alone.

**Local results, on the tree of `04c00b7`.** One core, lowest priority, under Python
3.9.25 and under 3.12.16: the test of the configuration script passes, in 1 min 45 s
and 1 min 10 s; the test of the memory script passes; both records are found again, 38
lines each, and the memory figures, 11 lines. `check_layout.py`: 115 code files within
200 lines. The other commands of the slice were not run again on this tree: no Rust
file, fixture or workflow changes since `1647433`, and the whole list runs again on the
feature branch after the merge.

**CI on the corrected tree.** At `04c00b7`, "Core correctness" passed with its six jobs
on the push ([51849991774](https://github.com/jeremienunez/tacosGPU/actions/runs/51849991774)) and on the pull request ([51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450)), and "Real model
import" passed on both architectures ([51849995443](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995443)). The three had passed at
`e2478ee`, before the last case: [51849700513](https://github.com/jeremienunez/tacosGPU/actions/runs/51849700513), [51849707583](https://github.com/jeremienunez/tacosGPU/actions/runs/51849707583), [51849707430](https://github.com/jeremienunez/tacosGPU/actions/runs/51849707430).

**Limits of this part.** The test replaces the file from inside the process that runs
the script, through `Path.open`, the way by which the scripts open a manifest: an
opening made another way would be counted as none, and the test requires exactly one.
It does not show a file replaced by another program at a moment of its choice. The
faults are one-time local runs on a copy.

## After the merge of the correction, 2026-12-25

[Pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21) was merged into the feature branch as `62140a2` at 21:39 UTC, on the
owner's word. Its tree is the tree of `cb46898`, the head that had been checked. The
validations of pull request 20 were run again on `62140a2`:

| Check | Result |
|---|---|
| "Core correctness", push [51851862853](https://github.com/jeremienunez/tacosGPU/actions/runs/51851862853) and pull request [51851866793](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866793) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)`, Python 3.12.3 | 61 tests pass on each, R01 to R04 among them; both records are found again, 38 lines each, and the 11 lines of the memory figures; the tests of both scripts pass |
| `wasm-test`, `minimum-rust` | 60 tests pass as `wasm32-wasip1` under Node.js and 61 with Rust 1.81.0, R01 to R04 among them |
| `lint`, `wasm-check` | passed |
| "Real model import", [51851866789](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866789) | R05, M08 and G01 pass on the real file on x86-64 and on native ARM64, each after failing when asked to run without it |
| local, one run on one core at the lowest priority: the 41 commands of the section "Review of pull request 20" | all passed; the scripts find their 137, 268, 54, 11 and twice 38 lines under Python 3.9.25 and 3.12.16; 61 tests on x86-64 and with Rust 1.81.0, 60 as WASM32; R05, M08 and G01 pass on the real file and R05 fails without it |

The owner merged the feature into `main` as `0ca192e` at 22:48 UTC. The tree of `main`
is the tree of `62140a2`. "Core correctness" passed on it with its six jobs,
[run 51859772440](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772440), and "Real model import" on both architectures, [run 51859772486](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772486).
