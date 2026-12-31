# TG-005 implementation — one token through one block

Branch `feature/tg-005-block`, cut from `main` at `3a43ec7`.

## Changed

- [q1.rs](../../../crates/tacosgpu-core/src/q1.rs): `Q1Matrix::gemv_f32` adds its 32-bit products, in the order of the
  columns, in a 64-bit sum that is rounded once to 32 bits. It added them in a 32-bit
  sum. Its refusals and their order are the same.
- [block/](../../../crates/tacosgpu-core/src/block/), a new folder of three files and the `mod.rs` that declares them:
  - `working.rs`: `ModelConfiguration::block_working_len`, the count of values of the
    working row of a block for a count of visible tokens, and the cut of that row into
    the ten rows that a block computes in;
  - `advance.rs`: `BlockWeights::advance`, one token through one block;
  - `scores.rs`: `ModelWeights::write_scores`, the scores of the output from the last
    state of a token.
- [model/block_weights.rs](../../../crates/tacosgpu-core/src/model/block_weights.rs): the weights of a block keep the configuration that was
  read with them, and give it with `configuration()`. [model/weights.rs](../../../crates/tacosgpu-core/src/model/weights.rs) hands it
  over when it finds a block. Nothing else of the reading changes.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) declares the new folder. No dependency, no `unsafe`, no allocation; the core
  stays `no_std`. The kernel `Error` gains no variant.
- The second writing, in Python, with no code of the crate:
  - [block_whole.py](../../../scripts/block_whole.py): a sum of products on whole numbers, without the arithmetic of the
    processor;
  - [block_mirror.py](../../../scripts/block_mirror.py): the product of a table, one step of a block, the scores, and the
    length of the working row;
  - [block_exact.py](../../../scripts/block_exact.py): the exact check of a product, and of each of the eighteen results
    of a step through the checks of the earlier slices;
  - [block_orders.py](../../../scripts/block_orders.py): ten other ways to add, and the five rows that tell the definition
    from them;
  - [model_block.py](../../../scripts/model_block.py): writes the record, `--write` or `--check`;
  - [its test](../../../scripts/tests/test_model_block.py).
  [model_weights.py](../../../scripts/model_weights.py) gains `small_model(manifest)`, which gives what it builds to both
  scripts: one reading of the manifest and one limit of values.
- A record: [small_block.tsv](../../../fixtures/block/small_block.tsv), 37 lines, with [its page](../../../fixtures/block/README.md). No weight is committed.
- [block_reference.py](../../../scripts/block_reference.py) and [its test](../../../scripts/tests/test_block_reference.py): a second record,
  [first_block.tsv](../../../fixtures/bonsai-1.7b/first_block.tsv), 17 lines, of what another engine gives after the first block of the
  pinned file. The script computes nothing: it reads three files, each held to its
  length and to its SHA-256.
- [tests/block.rs](../../../crates/tacosgpu-core/tests/block.rs): six tests for [B01 to B06](../../../features/block.feature), through [block_record.rs](../../../crates/tacosgpu-core/tests/support/block_record.rs),
  which reads the lines of the record. [tests/model_block.rs](../../../crates/tacosgpu-core/tests/model_block.rs): B07, on the real file.
- [ci.yml](../../../.github/workflows/ci.yml): three steps in the `test` job, on both Linux runners: the record of the
  block reproduced, the test of its script, the test of the reference script.
  [model.yml](../../../.github/workflows/model.yml): the three files of the other engine fetched at a pinned revision, the
  committed record rebuilt from them, the test of the reference script on these files,
  B07 required to fail without the model file, then B07 on the file.
- A new page, [BLOCK.md](../../../docs/BLOCK.md), and what the earlier pages say of the product, of the
  working rows and of the weights of a block: [FORMAT.md](../../../docs/FORMAT.md), [MEMORY.md](../../../docs/MEMORY.md), [WEIGHTS.md](../../../docs/WEIGHTS.md),
  [DEVELOPMENT.md](../../../docs/DEVELOPMENT.md), the [README](../../../README.md) and [CONTEXT.md](../../../CONTEXT.md).

## Design

- **One way to add in the crate.** The attention already added 32-bit products in a
  64-bit sum rounded once, which is the scalar code of the reference runtime. The
  product of a table now does the same. Scenarios Q11 to Q14 give sums that both ways
  hold exactly, so their fixtures did not change by one word.
- **A sum may leave the range and come back.** The 64-bit sum holds it. Only the result,
  once rounded to 32 bits, is looked at. A product that is itself infinite makes the
  sum infinite or not a number, and is refused.
- **A block takes its figures from its weights.** `advance` asks no size, no epsilon and
  no plan: the weights of a block carry the configuration of the one reading of the
  file. A caller cannot compute a block with the figures of another file.
- **The caller owns every row, and one working row serves all.** The ten rows that a
  block computes in are cut from one row of the caller. Their lengths are written once,
  in one array, which the count and the cut both read: they cannot disagree.
- **Lengths, then values, then the computation.** Every length is looked at before any
  value, and every value that the block reads before anything is written. The last row
  of keys and of values is the place of the token, and the working row is working
  space: neither is read, so both may hold anything.
- **The steps in the order of two sources.** The order was read in the reference runtime
  and in the reference computation of another engine, BitGPU, which share no code. The
  page gives both places. The value of a token is neither normalized nor turned.
- **The table of the position is written at each call.** A block does not know that the
  block before it wrote the same table. Once per token would do; the cost was not
  measured, and is named on the page.
- **A new exact check for the product, and why.** The check that the attention uses for
  a sum of products works on fractions: measured, 109 seconds for the terms of one block
  of the small model under Python 3.9. The new one works on whole numbers and gives the
  word itself: each product rounded to 32 bits, each addition to 64, the sum to 32. The
  test holds the two against each other on 779 short sums, and on 209 more that both
  find out of range.
- **Rows made to tell.** A drawn row gives nearly the same word however its products
  are added. Five rows are made so that each of ten other ways gives another word, and
  the script computes each other way and refuses a row that does not tell it apart.
- **The pinned file through another engine.** The Python writing holds every value as a
  Python number and refuses the pinned model. BitGPU publishes the state of 12 tokens
  at several places of its own computation on the same file. Its additions are made in
  another order, so its values are near ours and not the same words: B07 holds a
  distance, and two controls show that this distance sees the positions.

## Found while writing

Found by reading each claim against a test, and by the first runs, before the faults
below were tried.

1. **An overflow that a block cannot reach.** The comment of `advance` and the page
   listed `SizeOverflow` among the refusals of a block. The count of the working row
   passes the largest number of the machine only for a count of visible tokens whose
   rows of keys cannot exist. The refusal belongs to `block_working_len`, where B05
   holds it, and is no longer listed for a block.
2. **A largest distance that dropped what is not a number.** B07 kept the largest
   distance with the `max` of two floats, which gives the other value when one is not a
   number: a state that held such a value would have passed. Each distance is now
   required to be finite before it is compared.
3. **A control of B07 that I had assumed wrong.** I expected the comparison to see a
   block that counts its positions from another start. It cannot: rotary positions count
   only through their differences. B07 now says both things: the same tokens all one
   position further stay within the distances, and twice as far apart they are more
   than a thousand times further.
4. **A row of the matrix that claimed the test of another.** The row of B05 said that a
   working row one value short is refused. B04 holds that. Corrected.
5. **A claim of B06 that no test held**: that the state is left intact by a refusal of
   the scores. The state is only read, by its type; the sentence was removed from the
   scenario.
6. **Two accepted cases of the scope that no line held**: the largest position that 32
   bits hold, and a state of zeros. The record gained two `edge` lines, and B03 holds
   them.
7. **A sentence of the page of the fixture that no test held**, about the count of
   zeros with a minus sign in a result. Removed.
8. **Figures of the page that only a loose test held**: the counts of the sums on whole
   numbers, and the largest distances of a normalization and of a gated activation. The
   test now holds the counts as written, and the sentence that the script prints.
9. **In the test of the reference script, a sum of floats** stood for the size of a
   state. It is now computed on fractions. A failure to rebuild the committed record
   stopped the test before its other problems were shown: it is now one problem among
   them.
10. **A rounding made twice in the reference script.** The size of a state was rounded
    to 32 bits, then rounded again when its word was written. The first rounding was
    removed; the record is the same bytes.

## Found by the deliberate faults

Faults were put one at a time in throwaway copies, each with its own build directory;
the [validation record](03-validation.md) lists them. The copy without a fault passes before and after
each series.

- **In the reference script, 31 faults.** A first run let three pass. One changed
  nothing by construction, the rounding of item 10 above: it was replaced by another
  fault. Two were holes of the test: the record opened a second time for the
  comparison, and a difference that does not stop the check. The test now runs the
  command itself, refuses 20 altered records and counts the openings of each file.
- **In the second writing of the block, a first series of 83 faults.** Seven passed.
  Each has its case now:
  - a 64-bit sum that keeps 54 digits: 1 + 2^-24 + 2^-53 is 1 with 53 digits;
  - a product out of the range that does not stop the sum: two such products of
    opposite signs give no word;
  - the allowance of a product never refused: held to a far smaller share, the right
    word itself is refused;
  - a state of another length taken by the mirror of a block: a state of twice the
    width, with a value that is no number, is refused for its length. Writing that case
    showed that the mirror of the scores answered `NonFiniteInput` there, where the
    engine refuses the length first: the mirror was corrected, its case first;
  - the check of the product of a table by its drawn row, removed from the script: the
    written rows still refused a mirror that adds another way. The case gives a wrong
    product for the drawn row only;
  - the check of the scores, removed from the script;
  - the record read after the computation, not before. The previous run had set this
    one aside as changing no answer. It changes when the refusal comes, which the script
    states in a comment: the case now counts the computations before the refusal.
- **In the Rust code, a first series of 99 faults.** Two passed, and each showed
  something that the record did not hold:
  - *the products of each group of 128 weights added in a sum of their own.* It is the
    natural way to write the loop. The three written rows put all their values in the
    first group. Two rows were added: `groups`, and `lanes` for sums kept apart one
    column after the other, as a kernel that works on several values at once makes
    them;
  - *another epsilon in the normalization of the output.* The three states after the
    last block are large, and their mean square swallows the epsilon: no recorded score
    depended on it. The record gained the scores of a row of the table of tokens, taken
    as it is, which is small.
- **Checks written once.** The script held the steps of the text and the two steps at
  an edge with two calls of the same check, and the same for the scores. A check removed
  from the second call would be seen only by a case that runs the script for a minute.
  One function now makes a step and holds it, and one the scores.
- **My own fault during the first series.** I moved the throwaway copy to a newer
  commit while the closing run of the series was still using it: that run failed, and
  proves nothing. The whole series was run again, 94 faults on the tree of `80268f9`.
- **In that second series, one fault passed**: the sum for each group, one of the ten
  other ways to add, made to add 64 weights at a time and not 128. The script and its
  test only required each other way to differ from the definition on the written rows,
  and a way with another size of group still differs: the row `groups` would have been
  held against a way that the page does not name. The test now holds each of the ten
  ways to sums short enough to be made by hand, 25 in all (`0fd4d2d`). Three faults of
  the same kind were added to the series, which has 97; the six that touch the other
  ways were run again on that test.

## Deviations from the scope

- **One scenario more, B07, on the pinned file.** The scope left a block on the pinned
  file out: no other source said what it must give. On 2026-12-26 the owner pointed to
  BitGPU, another of the references of the project, which publishes such values. B07
  holds the first block against them, within a distance. The comparison with the
  reference runtime stays out, for TG-006.
- **A second source for the order of the steps**, the reference computation of BitGPU,
  beside the reference runtime.
- **Five written rows, not three, and ten other ways to add, not five.** The two rows
  more come from a deliberate fault.
- **Three lines of the record that the scope did not list**: two tokens at an edge, and
  the scores of a row where the epsilon weighs.
- **Five Python files, not one**, for the limit of 200 lines, each with one subject.
- **One function moved in the script of the weights**: `small_model`, so that both
  scripts build the file through the same reading. Its record and its test are
  unchanged.
- **`SizeOverflow` is not a refusal of a block**, though the scope does not say so
  either way: see item 1 above.
- **A third-party file in the workflow of the real model.** The step that rebuilds the
  record of B07 fetches three files of another repository at a pinned revision. If that
  repository goes, the step fails and the committed record stays. The record derives
  from a repository under the MIT licence; the page of the fixture names its source and
  its licence. The licence of this project is still to be chosen by its owner.
- **Two measures that the scope did not ask**, on the page as one measure on one
  machine: the time of the script, and the 12 tokens through the 28 blocks of the
  pinned file by a throwaway program, compared with the scores that BitGPU recorded.
  No test holds the second.

## Review of pull request 24

The owner reviewed [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) at `5a82d14`: every check passed, no blocking
fault, four remarks of the third priority. He asked that the whole of the validation not
be replayed for them. The correction is on `correction/tg-005-block/pr-24`, cut from the
feature branch at that commit and proposed as [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25) into the
feature branch. Each remark was reproduced on `5a82d14` before anything changed.

1. **What B07 shows of positions (P3.1).** The page said that positions count only
   through their differences, up to the last digits, and that B07 shows it; the scenario
   said it too. B07 shows one move, of one place, of 12 tokens at the positions 0 to 11,
   within its two distances. Far enough the sentence is false: a position becomes a
   32-bit float before its angles are computed, so 16,777,216 and 16,777,217 share a
   table. Reproduced with the mirror of the positions, on the plan of the small model
   and on the one of the pinned model. The page, the scenario and the comment of the
   test now say what is tested and no more, and the page points to the limits of the
   [positions page](../../../docs/POSITIONS.md). B03 gained a step that no test of the block held: at those two
   positions a block gives the same words, and other words one place before and one
   place after. The sentence came in `97e8c4a`, the step of the scenario in `7ca6fa3`.
2. **The paths of the workflow of the real model (P3.2).** A change limited to
   `scripts/tests/test_block_reference.py` or to `scripts/model_weights.py` did not
   start that workflow, though its steps run the first on the files of BitGPU and the
   reference script reads the configuration and compares the records through the
   second. The step came in `2c377ec`. Both paths are added to both lists, as the review
   writes them. A new test, [test_workflow_paths.py](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py), run by the core workflow,
   reads the workflow as text: the two lists are the same, every path exists, every
   script and every Rust test that a step runs is in both, and so are these two files.
   It alters the text 58 times and wants each alteration reported by its name.
3. **What a token sees (P3.3).** The script said that it refuses a record where a token
   saw nothing of those before it. It did not: with the state of token 0 at position 3
   computed without the rows of the first token, `distinct`, written in `e67878e`,
   found 37 distinct results. Only the comparison with the committed record refused.
   The script now takes that token through block 0 a second time, from the same state
   at the same position with no row before it, and records its state: one `alone`
   line, 38 lines in all. The engine gives the same fingerprint in a new step of B03,
   which also requires another state than with the first token, and the same key and
   value. A second token that saw nothing would now give that state twice, and
   `distinct` refuses it. The docstring, the page and the README of the record say
   what `distinct` holds and what it does not. The test of the script takes the token
   through the block both ways, wants each state as a line of the record, and holds
   the state of the token alone by hand: with one share of 1, each head hears the
   value of its group of keys, word for word. It also gives `distinct` a record where
   the third token saw the first only: not refused, as the page now says, and refused
   by the comparison with the committed record.
4. **From the last, and two by two (P3.4).** With `reverse` written as `pairs`, or
   `pairs` as `reverse`, the 25 sums made by hand of `0fd4d2d` still passed: both give
   0 on the one sum that held them. The sum of the review is added as written: large,
   minus large, small gives 0 from the last and 1 two by two. Of the same kind, in a
   commit of its own: a table of every way against every other showed two more
   exchanges that passed, `wide_products` written as `factored` and `by_groups` written
   as `factored`. Each is now held on a sum where the two differ: 29 sums. The test
   also requires that, for each of the ten ways, no other way and not the definition
   gives every word written for it.

Seen and left to the owner, in the limits of the [block page](../../../docs/BLOCK.md): the scripts that
the workflow of the real model runs import 18 modules of the earlier slices in chain:
`attention_exact`, `attention_mirror`, `operator_cases`, `operator_exact`,
`operator_float32`, `operator_fractions`, `operator_mirror`, `operator_oracle`,
`oracle_gguf`, `oracle_gguf_fixture`, `position_cases`, `position_elementary`,
`position_exact`, `position_exact_rotary`, `position_fractions`, `position_mirror`,
`position_oracle` and `weights_file`. They are in neither list. A
change limited to one of them runs its own checks in the core workflow on every push,
and not the steps on the real file. Listing them makes that workflow, which fetches the
248 MB model on two runners, start more often: his choice.

Kept as it was: the `alone` line holds one token in one block. What the other steps saw
is held by the committed record and by the engine that builds it, not by `distinct`.

## Commands

```sh
python3 scripts/model_block.py --check fixtures/block/small_block.tsv
python3 scripts/tests/test_model_block.py
python3 scripts/tests/test_block_reference.py
python3 scripts/tests/test_workflow_paths.py
cargo test --locked --offline -p tacosgpu-core --test block
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_block -- --ignored
```
