# TG-005 validation — one token through one block

Tested revision, 2026-12-26, branch `feature/tg-005-block`: `98d2b5a`, the last commit
that changes code, tests, workflows or pages. On GitHub runners and on one local
machine. The records of the run were committed after it and change none of these.

## CI on native runners

`Core correctness` passed for `98d2b5a` with rustc 1.100.1 and Python 3.12.3:
[run 51967101021](https://github.com/jeremienunez/tacosGPU/actions/runs/51967101021) on the push and [run 51967105351](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105351) on pull request 24 (#24), six jobs
each.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | the script reproduces the 37 lines of the record of the block and prints its largest distances, 2.725 for a normalization and 2.152 for a gated activation among them. Its test passes: 779 sums on whole numbers give the words of the check on fractions and 209 leave the range for both; 17 wrong products refused; 10 other ways to add told apart by the written rows, held to 25 sums made by hand, and 10 mirrors that add another way refused; 36 wrong results of a step refused, each by the check of its operation, 2 operations whose mirror passes one step away and not at twice the value, 8 steps made with the weights, rows, position or state of another, 3 wrong scores; 6 wrong answers of the mirror give no record; 39 altered records refused, 2 checks write nothing, the record opened once, 5 commands refused at once; the manifest of the pinned model refused under 48 MiB. The test of the reference script passes on files that it writes itself: 17 lines, 23 files refused, 7 commands refused with nothing written, a file far too long refused under 96 MiB, 20 altered records, each file opened once. The scripts of the earlier slices still match their 60, 38, 38, 137, 268 and 54 lines and the memory figures their 11; registry (68 mapped, 12 future, 80), oracle, ICM and layout checks, 131 code files within 200 lines; the six tests of `tests/block.rs`, B01 to B06, pass with the 62 other tests of the core, the unit test of the 1-bit view and the doctest; B07 reported as ignored, with G01, M08, R05 and V04; release build and both benchmark smoke runs |
| `test (ubuntu-24.04-arm)`, native ARM64 | the same steps and counts. The script, in Python on ARM64, writes the same 37 lines with the same distances; the Rust tests build the same file and find them |
| `wasm-test` | the six tests of `tests/block.rs` pass as `wasm32-wasip1` under Node.js 22.23.5, with the 62 other tests of the core, the unit test and the doctest: 70 in all |
| `wasm-check` | the core compiles for `wasm32-unknown-unknown` |
| `lint` | `cargo fmt --all --check`, then Clippy on every target with warnings as errors |
| `minimum-rust` | the workspace tests with rustc 1.81.0, B01 to B06 included |

`Real model import` passed for `98d2b5a` on x86-64 and on native ARM64, with Python
3.12.16: [run 51967105333](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105333). On each runner, after the steps of the earlier slices
(the manifest of the pinned file rebuilt, 348 lines; G01, M08, R05 and V04, each
failing without the file and passing on it):

| Step | Result |
|---|---|
| three files of BitGPU fetched at the revision `fb2d6c0` | fetched |
| the record of the first block rebuilt from them | 17 lines identical |
| the test of the reference script, on these files | passes, and builds the committed record again from them |
| B07 without the model file | fails: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| B07 on the whole pinned file | passes, in 1.3 seconds on x86-64 and 2.1 on ARM64 |

On both runners B07 prints the same three lines, which are also those of the local run:

```
largest distance of a value: 1.2874603e-5; of a size: 4.5776367e-5
one position further: 1.2636185e-5; of a size: 4.5776367e-5
twice as far apart: 1.3393147e0; of a size: 6.0783806e0
```

The three workflows had also passed three commits earlier, on `f568140`: runs
[51963280451](https://github.com/jeremienunez/tacosGPU/actions/runs/51963280451), [51963294379](https://github.com/jeremienunez/tacosGPU/actions/runs/51963294379) and [51963294370](https://github.com/jeremienunez/tacosGPU/actions/runs/51963294370).

## Local environment

Linux 6.12 x86-64, commands pinned to 2 cores at low priority. rustc and cargo 1.95.0,
rustc 1.81.0 for the declared minimum version, Python 3.9.25 and 3.12.16, Node.js
26.15.1 for the WASI runner. Offline, locked dependencies.

## Local results

One run of 65 commands on the tree of `e8cf594`. All 65 passed.

| Command | Result |
|---|---|
| `python3 scripts/model_block.py --check fixtures/block/small_block.tsv` | 37 lines identical, with the distances of the CI run, under Python 3.9.25 and 3.12.16; 97 seconds under 3.9, 68 under 3.12 |
| `python3 scripts/tests/test_model_block.py` | passed under both, with the counts of the CI run but for the sums made by hand, added after; 136 seconds under 3.9, 92 under 3.12 |
| `python3 scripts/tests/test_block_reference.py` | passed under both, on files that the test writes |
| `python3 scripts/block_reference.py --from <the three files of BitGPU> --check fixtures/bonsai-1.7b/first_block.tsv` | 17 lines identical, under both |
| the same test with `TACOSGPU_BITGPU_FORWARD` set to these files | passed under both: the committed record built again from them |
| `python3 scripts/model_weights.py --check …`, `tests/test_model_weights.py` | 60 lines identical; passed, under both |
| `python3 scripts/model_configuration.py --check …` for both records, `tests/test_model_configuration.py` | 38 lines identical twice; passed, under both |
| `python3 scripts/model_memory.py --check …`, `tests/test_model_memory.py` | 11 lines identical; passed, under both |
| the oracles of the operators, of the positions and of the attention, `--check`, and their tests | 137, 268 and 54 lines, with the largest distances of their slices; passed, under both |
| `python3 scripts/check_bdd.py` | 68 mapped Rust tests, 12 future scenarios, 80 total, under both |
| `python3 scripts/check_oracle.py`, `check_icm.py`, `check_layout.py`, `tests/test_layout.py` | passed, under both; 131 code files within 200 lines |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | no warning, both crates checked again after their sources were touched |
| `cargo test --workspace --locked --offline` | 7 + 17 + 6 + 4 + 9 + 4 + 9 + 9 + 3 tests, the unit test, 1 benchmark test and 1 doctest passed: 71; 5 ignored (G01, M08, R05, V04 and B07 need the model file) |
| `cargo +1.81.0 test --workspace --locked --offline` | the same counts, all passed |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `cargo test … -p tacosgpu-core --target wasm32-wasip1` under Node.js | 70 passed, the 6 of the block included; 5 ignored |
| `cargo build --workspace --release --locked --offline`, `cargo test --release … -p tacosgpu-core` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `git diff --check` | clean |
| R05, V04 and B07 without the file | each fails: "set TACOSGPU_BONSAI_GGUF" |
| R05, M08, G01 and V04 on the pinned file of 248,302,272 bytes | each passes |
| B07 on the pinned file | passes, in 10.5 seconds: the three lines above, to the last digit |

Two commits follow `e8cf594`. `0fd4d2d` adds a case to the test of the script, the sums
made by hand; `98d2b5a` changes two pages. No script, fixture, workflow or Rust file
changes. On the tree of `0fd4d2d`, in a copy:

| Command | Result |
|---|---|
| `python3 scripts/tests/test_model_block.py` | passed under Python 3.9.25, in 109 seconds, and under 3.12.16, with the counts of the CI run |
| `python3 scripts/check_icm.py`, `check_layout.py`, `git diff --check`, on `98d2b5a` | passed; 131 code files within 200 lines; clean |

## Two writings, one result

The crate and the Python script each build the file of the small model and each
compute a block on it. Neither reads the other.

- The script wrote its first record, 32 lines, under both Pythons, byte for byte the
  same, before any Rust code of the slice existed. Each line added since came from the
  script, under both Pythons, and the Rust tests then had to find it.
- The Rust tests build the file from the `payload` lines of the record of the weights
  and find the length of 192,768 bytes and the fingerprint `b59f14741d0b78c9` that the
  script states for its own bytes. Only then is anything computed.
- B01 finds the 15 products and the 5 written rows, B03 the 18 fingerprints of the six
  steps and the 6 of the two tokens at an edge, B06 the 15 scores of the three tokens
  and the 5 of the row taken from the table, B05 the three lengths of the working row.
  Word for word.
- In Python each result is held twice: the mirror computes it with the 64-bit floats of
  the processor, and the check computes it again without them — a product on whole
  numbers, an addition, a rotation and the attention on fractions. A normalization and
  a gated activation are held within their stated distance.
- The record tells the definition from ten other ways to add. The script computes each
  and refuses a row that does not tell it apart; the test holds each of the ten to sums
  made by hand, 25 in all, so that a way cannot quietly become another.
- On the real file the second source is another engine, BitGPU, which shares no code
  with the crate nor with the Python script, and adds in another order: B07 holds a
  distance. The table of tokens is the exception: a lookup adds nothing, and the 12
  rows must have the recorded fingerprints, word for word.
- The small model has a different size in each place: a width of 256, 6 heads of
  queries on 2 heads of keys, a feed-forward of 512. Faults A16, A17, A20, A25, A36 and
  A46 below exchange two gains, two tables or two blocks: each fails on it.

## Deliberate faults in the Rust code

Each fault was put alone in a throwaway copy of the tree, built in a directory of its
own, and `cargo test -p tacosgpu-core --test block` was run. The copy without a fault
passes before and after each series. 101 faults, and each makes a test fail. The right
column names the scenarios that fail.

| Fault | Fails |
|---|---|
| P01 the products are added in a 32-bit sum | B01, B03, B04, B06 |
| P02 the products are kept in 64 bits | B01, B02, B03, B04, B06 |
| P03 the products are added from the last to the first | B01 |
| P04 the values of a group are added first, then multiplied once by the scale | B01, B02, B03, B04, B06 |
| P05 the products of a group are added apart, then the groups | B01 |
| P06 the length of the row is not checked | B02 |
| P07 the length of the result is not checked | B02 |
| P08 a longer row is accepted | B02 |
| P09 a shorter row is accepted | B02 |
| P10 a longer result is accepted | B02 |
| P11 a shorter result is accepted | B02 |
| P12 an infinite value of the row is accepted | B02 |
| P13 a value of the row that is not a number is accepted | B02 |
| P14 the last value of the row is not checked | B02 |
| P15 the values are checked before the lengths | B02 |
| P16 a result out of the range is written | B02, B04 |
| P17 an infinite result is written | B02 |
| P18 a result that is not a number is written | B02 |
| P19 the sum is checked before it is rounded to 32 bits | B02 |
| P20 a sum that leaves the range on the way is refused | B01, B02 |
| P21 a sum over the largest value is refused before it is rounded | B02 |
| P22 the sign of each weight is the opposite | B01, B02, B03, B04, B06 |
| P23 the bits of a byte are read from the high one | B01, B03, B04, B06 |
| P24 only the first row of a result is refused when out of range | B02, B04 |
| P25 the products are added in two sums kept apart, even and odd columns | B01 |
| P26 the products are added in eight sums kept apart, one for each bit of a byte | B01 |
| W01 the count forgets the visible tokens | B03, B04, B05, B06 |
| W02 the count is added without a check | B05 |
| W03 a working row one value short is accepted | B04 |
| W04 a longer working row is refused | B03, B04, B05 |
| W05 two rows of the width are counted, not three | B03, B04, B05, B06 |
| W06 one row of queries is counted, not two | B03, B04, B05, B06 |
| W07 one head is counted, not two | B03, B04, B05, B06 |
| W08 one row of the feed-forward is counted, not two | B03, B04, B05, B06 |
| W09 the whole working row is cleared before it is cut | B04, B05 |
| A01 the length of the state is not checked | B04 |
| A02 no row of keys is accepted | B04 |
| A03 keys that are not whole rows are accepted | B04 |
| A04 values that are not as many as the keys are accepted | B04 |
| A05 more values than keys are accepted | B04 |
| A06 fewer values than keys are accepted | B04 |
| A07 a value of the state is looked at before the lengths | B04 |
| A08 the state is not checked before the block starts | B04 |
| A09 the keys of the tokens before are not checked before the block starts | B04 |
| A10 the values of the tokens before are not checked before the block starts | B04 |
| A11 the last value of the keys before is not checked | B03, B04, B05, B06 |
| A12 the last value of the values before is not checked | B03, B04, B05, B06 |
| A13 the last value of the state is not checked | B04 |
| A14 the place of the token in the keys is checked too | B03 |
| A15 the place of the token in the values is checked too | B03 |
| A16 the first normalization takes the gains of the feed-forward | B03, B04, B06 |
| A17 the second normalization takes the gains of the attention | B03, B04, B06 |
| A18 the state is not normalized before the attention | B03, B04, B06 |
| A19 the state is not normalized before the feed-forward | B03, B04, B06 |
| A20 the key is made with the table of the values, the value with the table of the keys | B03, B04, B06 |
| A21 the queries are not normalized | B03, B04, B06 |
| A22 the queries are not turned | B03, B04, B06 |
| A23 the key is not normalized | B03, B04, B06 |
| A24 the key is not turned | B03, B04, B06 |
| A25 the gains of the queries and of the keys are exchanged | B03, B04, B06 |
| A26 the value is turned too | B03, B04, B06 |
| A27 the value is normalized too | B03, B04, B06 |
| A28 every token is turned as at position 0 | B03, B04, B06 |
| A29 every token is turned as one position further | B03, B04, B06 |
| A30 every token is turned as at twice its position | B03, B04, B06 |
| A31 the queries are turned before they are normalized | B03, B04, B06 |
| A32 the token sees itself only | B03, B04, B06 |
| A33 the token does not see itself | B03, B04, B06 |
| A34 the attention is not added to the state | B03, B04, B06 |
| A35 the attention replaces the state | B03, B04, B06 |
| A36 the gate is made with the table of the widening, the widened row with the table of the gate | B03, B04, B06 |
| A37 the widened row passes through the gate, not the gate | B03, B04, B06 |
| A38 the gated activation is skipped | B03, B04, B06 |
| A39 the narrowing reads the widened row | B03, B04, B06 |
| A40 the feed-forward is not added to the state | B03, B04, B06 |
| A41 the feed-forward replaces the state | B03, B04, B06 |
| A42 the feed-forward starts from the state before the attention | B03, B04, B06 |
| A43 the key of the token is written in the first row | B03, B04, B05, B06 |
| A44 the value of the token is written in the first row | B03, B04, B05, B06 |
| A45 another epsilon than the one of the file | B03, B04, B06 |
| A46 every block asked computes with the weights of block 0 | B01, B03, B06 |
| A47 a position over 2^24 is taken as 2^24 | B03 |
| A48 the highest bit of a position is dropped | B03 |
| A49 a state of zeros is refused | B03 |
| A50 a state of zeros is left as it is | B03 |
| A51 the largest position is refused | B03 |
| S01 the length of the state is not checked | B06 |
| S02 the count of the scores is not checked | B06 |
| S03 the length of the working row is not checked | B06 |
| S04 a working row one value short is accepted | B06 |
| S05 a longer working row is refused | B06 |
| S06 more scores than tokens are accepted | B06 |
| S07 fewer scores than tokens are accepted | B06 |
| S08 the state is not checked before the scores start | B06 |
| S09 the last value of the state is not checked | B06 |
| S10 a value of the state is looked at before the lengths | B06 |
| S11 the state is not normalized | B06 |
| S12 the scores are made from the state, not from the normalized one | B06 |
| S13 the state is normalized with the attention gains of block 0 | B06 |
| S14 the whole working row is cleared | B06 |
| S15 another epsilon than the one of the file | B06 |

A first series of 99 faults ran on the tree of `3ec0413`. 97 failed. Two passed, and
the record changed for each:

- P05, the products of each group of 128 weights added in a sum of their own. The three
  rows written then had all their values in the first group. The record gained the rows
  `groups` and `lanes`, and P25 and P26 were added to the series: sums kept apart, two
  or eight.
- S15, another epsilon in the normalization of the output. The three states after the
  last block are large and their mean square swallows the epsilon. The record gained
  the `direct` line, the scores of a row of the table of tokens taken as it is.

P05, P25, P26, A45 and S15 were then run on the tree of `80268f9`, with the copy
without a fault before and after: each fails, as the table says. The 96 others ran on
`3ec0413`; the sources of the crate did not change between the two, and the tests only
gained cases.

### On the real file

The 37 faults that change what a block computes were run a second time in a copy of the
tree of `80268f9`, against B07 on the pinned file, in release mode. The copy without a
fault passes before and after, with the same distances: 0.0000129 for a value and
0.0000458 for a size.

| Fault | B07 | Largest distance of a value, of a size |
|---|---|---|
| P01 the products are added in a 32-bit sum | passes | 5.72e-06, 1.53e-05 |
| P02 the products are kept in 64 bits | passes | 1.26e-05, 4.58e-05 |
| P03 the products are added from the last to the first | passes | 1.29e-05, 4.58e-05 |
| P04 the values of a group are added first, then multiplied once by the scale | passes | 1.29e-05, 5.34e-05 |
| P05 the products of a group are added apart, then the groups | passes | 1.29e-05, 4.58e-05 |
| P22 the sign of each weight is the opposite | fails | 6.69, 29.6 |
| P23 the bits of a byte are read from the high one | fails | 9.67, 52.6 |
| P25 the products are added in two sums kept apart, even and odd columns | passes | 1.29e-05, 4.58e-05 |
| P26 the products are added in eight sums kept apart, one for each bit of a byte | passes | 1.29e-05, 4.58e-05 |
| A16 the first normalization takes the gains of the feed-forward | fails | 13.4, 66.2 |
| A17 the second normalization takes the gains of the attention | fails | 3.57, 39.4 |
| A18 the state is not normalized before the attention | fails | 4.13, 31.3 |
| A19 the state is not normalized before the feed-forward | fails | 109, 1.75e+03 |
| A20 the key is made with the table of the values, the value with the table of the keys | fails | 5.87, 41.4 |
| A21 the queries are not normalized | fails | 4.22, 30.4 |
| A22 the queries are not turned | fails | 3.57, 14.8 |
| A23 the key is not normalized | fails | 4.14, 42.3 |
| A24 the key is not turned | fails | 2.69, 25.9 |
| A25 the gains of the queries and of the keys are exchanged | fails | 0.734, 2.61 |
| A26 the value is turned too | fails | 2.78, 9.74 |
| A27 the value is normalized too | fails | 67.6, 765 |
| A28 every token is turned as at position 0 | fails | 1.59, 7.01 |
| A29 every token is turned as one position further | passes | 1.26e-05, 4.58e-05 |
| A30 every token is turned as at twice its position | fails | 1.34, 6.08 |
| A31 the queries are turned before they are normalized | fails | 1.26, 13.9 |
| A32 the token sees itself only | fails | 3.72, 12.1 |
| A33 the token does not see itself | fails | 11, 29 |
| A34 the attention is not added to the state | fails | 6.66, 55.4 |
| A35 the attention replaces the state | fails | 0.132, 1.31 |
| A36 the gate is made with the table of the widening, the widened row with the table of the gate | fails | 2.53, 6.23 |
| A37 the widened row passes through the gate, not the gate | fails | 2.53, 6.23 |
| A38 the gated activation is skipped | fails | 11.2, 58.7 |
| A39 the narrowing reads the widened row | fails | 8.75, 54.9 |
| A40 the feed-forward is not added to the state | fails | 3.53, 46.8 |
| A41 the feed-forward replaces the state | fails | 5.18, 32.9 |
| A42 the feed-forward starts from the state before the attention | fails | 3.81, 25.1 |
| A45 another epsilon than the one of the file | passes | 1.29e-05, 4.58e-05: the fault changes nothing on this file |

28 of the 37 fail, from 0.132 away to 109 away, where 0.0001 is allowed. Nine pass,
and none of them is a hole of B07:

- **Seven ways to add** (P01 to P05, P25, P26). BitGPU itself adds in another order,
  so B07 holds a distance, and that distance cannot tell one order from another. The
  32-bit sum of P01 is even a little nearer to BitGPU than the definition is: its sums
  are 32-bit too. The way to add is held by B01, to the word, on the small model.
- **A29, every token one position further.** Rotary positions count only through their
  differences: this is not a wrong block. B07 says so itself, with its fourth line.
- **A45, an epsilon of 0.000001.** It is the epsilon of the pinned file: the fault
  changes nothing there. On the small model, whose epsilon is 0.00001, it fails B03,
  B04 and B06.

## Faults in the second writing

Each fault was put alone in a throwaway copy of the scripts and of the fixtures, and
`scripts/tests/test_model_block.py` was run under Python 3.12.16, without any compiled
file kept. The copy without a fault passes before and after each series.
97 faults, each part of each control removed alone, and each makes the test
fail. Y is the sum on whole numbers, M the mirror, E the exact checks, O the other ways
to add, B the script that writes the record.

| Fault | What stops the test |
|---|---|
| Y01 a product halfway between two floats goes to the odd one | the sums held against the check on fractions: 767 give the same word, where 779 and 209 are due |
| Y02 a product is cut, not rounded | the sums held against the check on fractions: 653 give the same word, where 779 and 209 are due |
| Y03 a sum halfway between two floats goes to the odd one | the sums held against the check on fractions: 776 give the same word, where 779 and 209 are due |
| Y04 a sum is cut, not rounded | the sums held against the check on fractions: 687 give the same word, where 779 and 209 are due |
| Y05 the 64-bit sum keeps 54 digits | the sums held against the check on fractions: 778 give the same word, where 779 and 209 are due |
| Y06 a 32-bit float keeps 25 digits | the sums held against the check on fractions: 681 give the same word, where 779 and 209 are due |
| Y07 a 32-bit float has a step under 2^-149 | the sums held against the check on fractions: 754 give the same word, where 779 and 209 are due |
| Y08 a product is not rounded to 32 bits | the sums held against the check on fractions: 765 give the same word, where 779 and 209 are due |
| Y09 the sum is not rounded to 64 bits at each addition | the sums held against the check on fractions: 778 give the same word, where 779 and 209 are due |
| Y10 a result of 2^128 is not infinite | a sum that reaches 2^128: the test stops on a value that 32 bits cannot write |
| Y11 a result is infinite from 2^127 | the sums held against the check on fractions: 731 give the same word and 257 leave the range, where 779 and 209 are due |
| Y12 a product out of the range does not stop the sum | two products out of range, of opposite signs: a word, where both checks must refuse |
| Y13 the allowance of a sum is ten times the stated one | the sums held against the check on fractions: 370 give the same word, where 779 and 209 are due |
| Y14 the exact sum forgets the last product | the sums held against the check on fractions: 390 give the same word, where 779 and 209 are due |
| M01 the mirror of the product takes a row of any length | the mirror of the product, a row one value short: no refusal |
| M02 the mirror of the product takes a value that is no number | a late value that is infinite or not a number: refused as a result, not as an input |
| M03 the mirror of the product gives a result out of the range | a result out of range: no refusal |
| M04 the mirror of a block takes a state of any length | a step from a state of twice the width, whose last value is no number: refused for the value, not for the length |
| M05 the mirror normalizes the state with the gains of the feed-forward | the script, run whole, does not write its 37 lines with the stated distances |
| M06 the mirror makes the key with the table of the values | the script, run whole, does not write its 37 lines with the stated distances |
| M07 the mirror does not normalize the queries | the script, run whole, does not write its 37 lines with the stated distances |
| M08 the mirror does not turn the key | the script, run whole, does not write its 37 lines with the stated distances |
| M09 the mirror turns every token as at position 0 | the script, run whole, does not write its 37 lines with the stated distances |
| M10 the mirror lets a token see itself only | the script, run whole, does not write its 37 lines with the stated distances |
| M11 the mirror does not add the attention | the script, run whole, does not write its 37 lines with the stated distances |
| M12 the mirror exchanges the gate and the widened row | the script, run whole, does not write its 37 lines with the stated distances |
| M13 the mirror narrows the gate, not the activated row | the script, run whole, does not write its 37 lines with the stated distances |
| M14 the mirror does not add the feed-forward | the script, run whole, does not write its 37 lines with the stated distances |
| M15 the mirror adds the feed-forward to the state before the attention | the script, run whole, does not write its 37 lines with the stated distances |
| M16 the mirror gives scores of the state, not of the normalized one | the script, run whole, does not write its 37 lines with the stated distances |
| M17 the mirror counts two rows of the width in the working row | the working row of a block small enough for the test, counted by hand |
| M18 the mirror forgets the visible tokens in the working row | the same count |
| M19 the mirror counts one head in the working row | the same count |
| M20 the mirror of the scores takes a state of any length | scores from a state of twice the width, whose last value is no number: refused for the value, not for the length |
| E01 the word of a product is not compared | a first product wrong in its last value: the script does not stop there |
| E02 only the first value of a product is checked | a first product wrong in its last value: the script does not stop there |
| E03 the last value of a product is not checked | a first product wrong in its last value: the script does not stop there |
| E04 the lengths of a product are not checked | a result one value short: the check reads past its end, and the test stops there |
| E05 a longer result of a product is accepted | a result one value more: no refusal |
| E06 a row that holds no number is not refused by the check of a product | a row that holds an infinite value: the check stops on it without its refusal |
| E07 the allowance of a product is not checked | the right words held to a share of 2^-60: no refusal |
| E08 the words of a product are compared as numbers | a negative zero for a sum of zeros: no refusal |
| E10 the first normalization is not checked | `normalized` one value short, and a step made from another state: refused by a later check, not by this one |
| E11 the product of the queries is not checked | `queries` wrong in its last value, then one value short |
| E12 the product of the key is not checked | `key` one value short; the tables of the keys and of the values exchanged |
| E13 the product of the value is not checked | `value` one value short: a later check reads past its end, and the test stops there |
| E14 the table of the position is not checked | `table` one value short; a step made at another position |
| E15 the normalization of the queries is not checked | the largest distances that the script prints are not the stated ones; in the first series, before that sentence was held: `queries_normalized` wrong in its last value, then one value short |
| E16 the rotation of the queries is not checked | the same sentence; in the first series: `queries_turned` wrong in its last value, then one value short |
| E17 the normalization of the key is not checked | `key_normalized` wrong in its last value, then one value short |
| E18 the rotation of the key is not checked | `key_turned` wrong in its last value, then one value short |
| E19 the attention is not checked | the same sentence; in the first series: a step that saw the keys of two tokens in the other order, a step that saw one token only, and three cases more |
| E20 the product after the attention is not checked | `attention` wrong in its last value, then one value short |
| E21 the first addition is not checked | `middle` one value short |
| E22 the second normalization is not checked | `feed_normalized` wrong in its last value, then one value short |
| E23 the product of the gate is not checked | `gate` one value short; the tables of the gate and of the widening exchanged |
| E24 the product of the widened row is not checked | `up` wrong in its last value, then one value short |
| E25 the gated activation is not checked | the same sentence; in the first series: `activated` one value short, a mirror whose gated activation gives twice its last value, and two cases more |
| E26 the last product is not checked | the same sentence; in the first series: `feed_forward` wrong in its last value, then one value short |
| E27 the last addition is not checked | `state` one value short; a first step wrong in the last value of its state, given to the script |
| E28 the attention is checked on the token alone | the script, run whole, does not write its 37 lines with the stated distances |
| E29 the table is checked for position 0 | the script, run whole, does not write its 37 lines with the stated distances |
| E30 the normalization of the scores is not checked | scores from a normalization doubled in its last value; scores made with a tenth of the epsilon |
| E31 the product of the scores is not checked | scores one short; scores wrong in the last one |
| O01 a written row need not tell the other ways apart | a table of zeros, whose rows tell nothing apart: no refusal |
| O02 the row of the order is not held against the pairs | the count of the other ways that a written row tells apart: 10 |
| O03 the row of the rounding is not held against the factored way | the same count |
| O04 the row of the groups is not held against a sum for each group | the same count |
| O05 the row of the lanes is held against two lanes only | the names of the four counts of sums kept apart |
| O06 the second half of the row of the lanes is two columns further, not sixteen | no row of the table of tokens tells every other way apart: the test stops on the refusal of the script |
| O07 the row of the groups has all its values in the first group | the same refusal |
| O08 a sum for each group adds 64 weights at a time | `by_groups` on a sum made by hand: 2.0, where 1.0 is due |
| O09 the sums kept apart are two, whatever the count asked | the sums kept apart on sums made by hand: 6 of the 16 are another word |
| O10 the factored way takes groups of 64 weights | `factored` on a sum made by hand: 2.0, where 1.0 is due |
| O11 a sum for each group adds 256 weights at a time | no row tells every other way apart: the refusal of the script |
| B01 two results of the record may hold the same values | two steps with the same state: no refusal |
| B02 one seed for the row of every table | the lines that the script writes are not the 37 of the committed record |
| B03 the positions are the places of the tokens | the script, run whole, does not write its 37 lines with the stated distances |
| B04 a token sees nothing of those before it | the script, run whole, does not write its 37 lines with the stated distances |
| B05 every block computes with the weights of block 0 | the script, run whole, does not write its 37 lines with the stated distances |
| B06 the state does not go from a block to the next | the script, run whole, does not write its 37 lines with the stated distances |
| B07 the products of the tables are not checked | a first product wrong in its last value: the script does not stop there |
| B08 the products of the written rows are not checked | mirrors that add another way: 7 of the 10 write their lines |
| B09 the steps are not checked | the script, run whole, does not write its 37 lines with the stated distances |
| B10 the scores are not checked | scores made with a tenth of the epsilon, and scores wrong in the last one, given to the script: a record |
| B11 --check and --write together | the commands that must be refused at once and the checks that must write nothing, 7 in all: a record is written |
| B12 the record is opened a second time for the comparison | a record replaced once opened: opened 2 times |
| B13 a difference does not stop the check | a check of a record altered in its last line: no refusal |
| B14 the record is read after everything is computed | a check of a file far too long: one computation before the refusal |
| B15 the record is read whole, whatever its length | a file of 256 MiB under a limit of 96 MiB: the memory is exhausted, where a refusal in words is due |
| B16 a refusal of the mirror is not put in words | a product that the mirror refuses: the refusal is not put in the words of the script |
| B17 the scores are those of the row of the token, before any block | the lines that the script writes are not the 37 of the committed record |
| B18 the token at an edge is at half the largest position | the script, run whole, does not write its 37 lines with the stated distances |
| B19 the state of zeros is the row of token 1 | the script, run whole, does not write its 37 lines with the stated distances |
| B20 the tokens at an edge see nothing before them | the script, run whole, does not write its 37 lines with the stated distances |
| B21 the direct scores are those of the row of token 1 | the lines that the script writes are not the 37 of the committed record |
| B22 the direct line is not written | the script, run whole, does not write its 37 lines with the stated distances |

The series ran on the tree of `80268f9`, 94 faults in two copies. 93 failed. One
passed, O08 in a first form: the sum for each group, one of the ten other ways to add,
made to add 64 weights at a time. The script and its test only required each other way
to differ from the definition on the written rows, and that way still differs. The test
gained 25 sums made by hand (`0fd4d2d`); O08 was written again, O09 to O11 were added,
and O06 to O11 were run on that test, the copy without a fault before and after: each
fails, as the table says. The 91 others ran on `80268f9`. The scripts did not change
after it; the test gained cases, and one hard stop of the test became one problem among
the others (`fb3b295`): E01 to E03 and B07 stop on it in the table.

A first series of 83 faults had run on the tree of `97e8c4a`, with the test of
`f28ce25`. Seven passed, and each has its case: the [implementation record](02-implementation.md#found-by-the-deliberate-faults) names
them. Its closing run was spoiled by my own handling of the copy, which I moved while
the run was using it: that is why the whole series was run again.

Where the table says that the test stops, the test fails on an error of its own and not
on a refusal that it asked for: E04, E06, E13 and Y10. Each still fails the test.

### The reference script

31 faults in `scripts/block_reference.py`, each alone in a throwaway copy, with
`scripts/tests/test_block_reference.py` under Python 3.12.16: each makes the test fail,
both when the test writes its own files and when it is given the three files of
BitGPU. A first run had let three pass: the [implementation record](02-implementation.md#found-by-the-deliberate-faults) says what
each became.

## Values at the edges

A check must not refuse a right value, on either side.

| Value | The crate | The script and its test |
|---|---|---|
| a sum that leaves the 32-bit range on the way and comes back | a result like another (B01) | not a case of the script |
| the largest finite 32-bit value as a result | accepted; a sum over it refused, in the last row only (B02) | 209 sums whose result leaves the range: no word from either check |
| two products out of range, of opposite signs | refused (B02) | no word given |
| position 4,294,967,295, the largest that 32 bits hold | accepted, with the recorded fingerprints (B03) | recorded, each result through its exact check |
| a state of zeros, the epsilon over zero | accepted, with the recorded fingerprints (B03) | recorded |
| a working row and a place of the token that hold no number before the call | the same words (B03) | not a case of the script: it has no working row |
| a longer working row | accepted, the same words, its end untouched (B05, B06) | not a case of the script |
| the largest count of visible tokens | accepted; one more is `SizeOverflow` (B05) | not a case of the script |
| a wrong length together with a value that is no number | `InvalidLength`: the length first (B02, B04, B06) | `InvalidLength` from the mirror of a block and from the mirror of the scores, for a state of twice the width |
| a record of 256 MiB | not a case of the crate | refused for its length, before anything is computed |

## Measures of time

One machine, one run each, two cores at the lowest priority. Nothing more is claimed
from them.

| What | Time |
|---|---|
| `model_block.py --check`, 37 lines | 97 seconds under Python 3.9.25, 68 under 3.12.16 |
| `tests/test_model_block.py` | 136 seconds under 3.9.25, 92 under 3.12.16 |
| B07, 12 tokens through the first block of the pinned file, three times, in release mode | 10.5 seconds locally; 1.3 and 2.1 on the runners |
| 12 tokens through the 28 blocks of the pinned file, then their 151,669 scores, by a throwaway program | 117 seconds on one core: about 10 seconds for one token |

The last line is the measure of the page, made once on 2026-12-26 and held by no test:
every score within 0.00004 of the one that BitGPU recorded, and the same five highest
tokens in the same order for each of the 12.

## Limits of this evidence

- A block is not a model. The tests chain two blocks by hand; nothing chains the 28
  blocks of the real file in a test, keeps the keys and the values of a text, or bounds
  them. No text is cut into tokens.
- B07 holds one block of the real file, on 12 tokens, one value in 32 and the size of
  each state, within a distance. It cannot tell one way to add from another. The 27
  other blocks and the scores of the real file were looked at once, by a program that
  is not in the repository.
- The distances of B07 are those of two engines that both multiply 32-bit values. They
  say nothing of the distance to the reference runtime, which rounds to 8 bits before
  each product: TG-006.
- The Python check of a normalization and of a gated activation is a distance, 6 and 5
  steps stated, 2.725 and 2.152 measured. A result one step away would pass that check.
  The Rust test and the script still give the same words.
- The refusals of a block and of the scores are held by the Rust tests alone. The
  Python mirror has those of the product and the refusal of a state of another length.
- The record of B07 comes from the repository of another project, fetched at a pinned
  revision by the workflow of the real model. If that repository goes, the step that
  rebuilds the record fails and the committed record stays.
- The script and the crate were written by the same author from the same page. The
  order of the steps was read in two sources, and the first block of the real file is
  held against one of them. A misreading that both writings share, in a later block or
  in the scores, would be seen by the one-off measure only.
- The 32-bit target was run under WASI with Node.js, not in a browser.
- The local machine is one x86-64 virtual machine; ARM64 results come from the CI
  runners. The series of faults and the measures of time are one-time local runs; the
  faults in the scripts ran under one Python.

## Review of pull request 24, `ce4910c` to `5151e47`

The owner asked that the whole of the validation not be replayed for four remarks of
the third priority. What ran is what the changes touch, once. The 65 local commands and
the three series of deliberate faults above were not run again, and the tests alone
were not pushed apart to see them fail on the runners: their failures are local.

### Before the correction

On `5a82d14`, by programs that are not in the repository:

- the mirror of the positions gives the same table at 16,777,216 and at 16,777,217, for
  the plan of the small model and for the one of the pinned model, and other tables one
  place before and one place after;
- the two lists of the workflow of the real model hold neither
  `scripts/tests/test_block_reference.py` nor `scripts/model_weights.py`, nor 18
  modules that its scripts import in chain;
- the record whose line of token 0 at position 3 holds the state computed without the
  rows of the first token, `becd7bfbeee5715c` for `cf0d2a919b645680`, passes `distinct`;
  the comparison with the committed record answers `line 25 differs`;
- of the 100 ways to give one of the ten ways to add the code of another or of the
  definition, four pass the 25 sums: `reverse` as `pairs`, `pairs` as `reverse`,
  `wide_products` as `factored`, `by_groups` as `factored`.

The tests of `ce4910c`, before any correction, under Python 3.12.16 and Rust 1.95.0:

| Test | Answer |
|---|---|
| `test_workflow_paths.py` | 4 problems: each of the two files is in the paths of neither event |
| `test_model_block.py` | 7 problems in one run: no `alone` line in the record; `a record whose second token saw nothing of the first` is not refused; 37 lines for 38, four times |
| B03 | fails: the engine gives `alone … state=fnv:becd7bfbeee5715c`, and the record has no such line |

The sum of the review and the step of B03 at 16,777,216 pass at that commit: the first
is refused only when one way is written as the other, the second states a limit.

### After the correction

On the tree of `5151e47`, on two cores at the lowest priority, once:

| Command | Result |
|---|---|
| `cargo fmt --all --check`, Clippy with `-D warnings` | clean |
| `cargo test --workspace --locked --offline`, Rust 1.95.0 | 71 passed, 5 ignored |
| the same with Rust 1.81.0 | 71 passed, 5 ignored |
| B07 without the file | fails |
| B07 on the pinned file | passes in 10.57 s, with the three distances of before, digit for digit |
| `test_workflow_paths.py`, Python 3.9.25 and 3.12.16 | 28 paths in each list, 58 altered workflows refused |
| `model_block.py --check`, Python 3.9.25 and 3.12.16 | 38 lines identical, the eight largest distances unchanged; 106 s and 74 s |
| `test_model_block.py`, Python 3.9.25 and 3.12.16 | passes: 29 sums made by hand, 2 states of the second token, 40 altered records refused; 149 s and 101 s |
| `test_block_reference.py`, Python 3.9.25 | passes |
| `check_bdd.py`, `check_layout.py`, `check_icm.py`, `git diff --check` | pass: 68 mapped tests, 12 planned; `model_block.py` is 198 lines long |

Not run locally: the WASM32 target, left to the runners.

The engine and the script give the new line the same fingerprint, and neither reads the
answer of the other: B03 failed on `alone … state=fnv:becd7bfbeee5715c` while the
record held no such line, and the script, run after it, wrote that fingerprint.

Faults, each made once by a program outside the repository, the tree untouched:

| Fault | Answer |
|---|---|
| the script makes the step of token 0 at position 3 in block 0 without the rows of the first token, mirror and exact check alike | refused: `two results hold the same values` |
| the same in block 1 | a record of 38 lines is given, which `distinct` lets through; the comparison with the committed record answers `line 26 differs` |
| the same for token 2 at position 11 in block 0 | the same: a record is given, and the comparison answers `line 27 differs` |
| each of the 30 ways to give one of the six named ways to add the code of another | each reported by a sum made by hand |
| `reverse` as `pairs`, `pairs` as `reverse`, the two of the review | reported, each by the sum of the review |

The last two faults in the script show what `distinct` does not hold, as the page now
says: the committed record does.

### On the runners

[51975294800](https://github.com/jeremienunez/tacosGPU/actions/runs/51975294800) and [51975381401](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381401) passed on `5151e47` with their six jobs: B01
to B06 with the new steps of B03 on x86-64, on native ARM64, as WASM32 under Node.js and
with Rust 1.81; the script writes the same 38 lines on both Linux runners, and the test
of the paths passes there. [51975381420](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381420), the workflow of the real model, ran because
the pull request changes its own file: B07 and the four other scenarios of the real
file pass on x86-64 and on ARM64.

The commit of the records after `5151e47` changes no code, test, workflow or fixture:
the records of this run, the TODO, the changelog and the BDD matrix. It carries
`[skip ci]`: the owner asked that the whole of
the checks not be replayed, and they ran on the tree that it leaves unchanged.

### Limits of this correction

- Nothing of the 229 deliberate faults of the slice was run again. The faults above are
  those that the four remarks name, and the exchanges between ways to add.
- The `alone` line holds one token in one block. A step that saw too little anywhere
  else is refused by the comparison with the committed record, not by `distinct`.
- The test of the paths holds the scripts that the steps name and the two files of the
  review, not the modules imported in chain: the 18 are named in the
  [implementation record](02-implementation.md#review-of-pull-request-24).
- B03 holds the shared table at 16,777,216 on the small model. On the pinned plan it
  was seen once with the mirror of the positions, and is held by no test.

## After the merge of the correction, 2026-12-26

[Pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25) was merged into the feature branch as `a738cf8` at 16:36 UTC, on the
owner's word. Its tree is the tree of `41b5598`, the head of the correction. The checks
of pull request 24 started by themselves on `a738cf8` and were read there:

| Check | Result |
|---|---|
| "Core correctness", push [51976394092](https://github.com/jeremienunez/tacosGPU/actions/runs/51976394092) and pull request [51976401443](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401443) | six jobs passed in each |
| `test (ubuntu-24.04)` and `test (ubuntu-24.04-arm)`, Python 3.12.3 | 71 tests pass on each, B01 to B06 among them, 5 ignored; the record of the block is found again, 38 lines; the test of the script passes with its 29 sums; the test of the paths of the workflow passes |
| `wasm-test`, `minimum-rust` | 70 tests pass as `wasm32-wasip1` under Node.js and 71 with Rust 1.81.0, B01 to B06 among them |
| `lint`, `wasm-check` | passed |
| "Real model import", [51976401442](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401442) | B07, V04, R05, M08 and G01 pass on the real file on x86-64 and on native ARM64, each after failing when asked to run without it; B07 at the same distances, 1.2874603e-5 for a value and 4.5776367e-5 for a size |

Nothing was run again locally after this merge: the owner asked that the whole of the
validation not be replayed for remarks of this size, and the tree is the one that was
checked before the merge.

The owner merged the feature into `main` as `c08c1ad` at 16:40 UTC. The tree of `main`
is the tree of `a738cf8`. "Core correctness" passed on it with its six jobs,
[run 51976900479](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900479), with the same counts of tests, and "Real model import" on both
architectures, [run 51976900473](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900473).
