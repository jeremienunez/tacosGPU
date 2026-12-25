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
