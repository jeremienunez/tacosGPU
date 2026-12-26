# TG-005 implementation — the weights of a model, as the views that the operators read

Branch `feature/tg-005-model-weights`, cut from `main` at `0ca192e`.

## Changed

- [model/](../../../crates/tacosgpu-core/src/model/), four new files:
  - `weights.rs`: `ModelWeights`, read once from a validated directory and the bytes
    behind it. It keeps the configuration, the table of tokens and the output gains,
    and gives a block by its number;
  - `payloads.rs`: the two walks of the reading, every payload whole and then every
    scale and every gain finite, and the two ways to turn a tensor into a view;
  - `gains.rs`: `Gains`, the view of a row of 32-bit floats stored low byte first;
  - `block_weights.rs`: `BlockWeights`, the 7 tables and the 4 gains of one block, each
    under the name of what it does.
- [q1.rs](../../../crates/tacosgpu-core/src/q1.rs): one function added at the end, visible inside the crate only.
  `over_walked_scales` builds the 1-bit view without walking its scales again, and a
  unit test holds its refusals. Nothing else of the file changes.
- [memory/refusal.rs](../../../crates/tacosgpu-core/src/memory/refusal.rs): `ModelRefusal` gains two variants, `TensorTruncated` and
  `TensorNotFinite`, each with the block and the name of the tensor. It loses none.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) exports `ModelWeights`, `BlockWeights` and `Gains`. No dependency, no
  `unsafe`, no allocation; the core stays `no_std`. The reader, the operators, the
  positions, the attention, the memory plan and the configuration read and refuse what
  they did.
- The second writing, in Python, with no code of the crate: [weights_file.py](../../../scripts/weights_file.py) writes
  the file of the small model, one seed per tensor; [model_weights.py](../../../scripts/model_weights.py) reads it back
  with the independent reader of the first slice of the reader, checks every weight and
  writes the record, `--write` or `--check`. [Its test](../../../scripts/tests/test_model_weights.py) alters the file, the manifest
  or the record at one place.
- A record: [small_weights.tsv](../../../fixtures/weights/small_weights.tsv), 60 lines, with [its page](../../../fixtures/weights/README.md). No weight is
  committed: the record states how each payload is drawn.
- [tests/weights.rs](../../../crates/tacosgpu-core/tests/weights.rs): three tests for [V01 to V03](../../../features/weights.feature).
  [tests/model_weights.rs](../../../crates/tacosgpu-core/tests/model_weights.rs): V04, on the real file. Both read through
  [weights_record.rs](../../../crates/tacosgpu-core/tests/support/weights_record.rs), which builds the file that the record describes and writes
  the line of a view.
- [ci.yml](../../../.github/workflows/ci.yml): two steps in the `test` job, on both Linux runners: the record
  reproduced, then the test of the script. [model.yml](../../../.github/workflows/model.yml): V04 required to fail
  without the file, then V04 on the file; the workflow also starts when the new test or
  its helper changes.
- [Weights page](../../../docs/WEIGHTS.md): what a view is, the names of the file and of the engine, what
  is checked at reading, each refusal and its order, limits.

## Design

- **The configuration first.** `ModelWeights::read` calls `ModelConfiguration::read`
  as it is, and keeps what it gives. No payload is looked at before the directory is one
  that the engine computes with, and weights cannot be paired with the configuration
  of another file.
- **Two walks, in the order of the table.** The first asks the reader for each payload
  and reads nothing of it. The second walks the scales of each table with the
  constructor that the 1-bit view already has, and the values of each gain. Each names
  the first tensor at fault in the order in which a block uses its weights: that order
  is stated, the order of a file is not.
- **A cut file is refused as cut.** The first walk ends before the second starts. A file
  that is both cut and holds a value that is no number always gets the same answer,
  whatever tensor holds the value.
- **A view is found again, not kept.** `ModelWeights` keeps the two views outside the
  blocks. A block is found when it is asked, by the names of its eleven tensors in the
  index of the directory. Keeping 11 views for each of 28 blocks would need an array
  whose length the file decides, which the core cannot allocate. A block past the last
  is not found: the configuration has refused a file that holds a tensor of one.
- **No second walk of the scales, and the measure behind it.** The 1-bit view walks its
  scales when it is built. The reading has just done so, and a block of the pinned model
  holds 393,216 scales. Measured once on the pinned file, in release mode on the x86-64
  machine of the development, on two cores at low priority, five rounds each: reading
  the weights takes 60 to 62 ms; asking for the 28 blocks takes 0.19 to 0.20 ms without
  a second walk, and 32 to 34 ms when each table walks its scales again. So
  `over_walked_scales` is the same view without the walk. It cannot be called from
  outside the crate.
- **Gains are written, not borrowed as floats.** A payload starts at a multiple of 32
  bytes of the file, but nothing says where the caller put the file in memory. Reading
  four bytes at a time needs no `unsafe` and no assumption about that place. The
  normalization takes a row of floats, so the caller gives one.
- **The names are those of what a tensor does.** `queries()`, `gate()`, `down()`: a
  caller never writes the name of a tensor of the file. The table of names is on the
  page, and the tests go through a list written apart, in the helper of the tests.
- **A small model with a file.** The record of the first slice gave a directory. This
  one draws a payload for each of its 24 tensors, each from its own seed, so that no two
  hold the same values: a view of the wrong tensor has another fingerprint. The script
  refuses to write a record where two fingerprints are equal.
- **The file is built twice.** The script writes its bytes; the helper of the Rust tests
  writes them from the record, with the directory builder of the first slice. Both must
  give the same length and the same fingerprint of all the bytes before anything is
  compared.
- **Each recorded weight is held to its word.** The script decodes a table with the
  mirror of the lookup of tokens, then requires each weight to be the scale of its
  block or its opposite, as its bit says. The scale is read from its bits by another
  function than the one that the mirror uses.
- **On the real file, the other way round.** V04 decodes every row through the view and
  packs it again as the format packs it. The bytes must have the checksum that the
  reader of llama.cpp recorded for the payload. No new script reads the real file.

## Found while writing

Found by reading each claim against a test, and by the first runs, before the faults
below were tried.

1. **The first record named two tensors wrong.** The script removed the length of
   `blk.N.` from every name, so the two tensors outside the blocks lost their first
   letters. Seen in the first record that it wrote. A name is now cut only when it
   starts with the name of a block.
2. **The script trusted its input.** Its first draft read the record of the
   configuration and checked it itself. It now takes the manifest and gives it to the
   script of the configuration first, so that every refusal of the first slice comes
   before a byte of the file is written: the order of the engine.
3. **A slow check, measured, then replaced.** The exact check of the lookup of tokens
   computes a scale as a fraction for each weight. On the 1,312,000 weights of the small
   model the script took 38 seconds under Python 3.9 and 24 under 3.12. A check of its
   own for whole tables reads the scale once for each block and compares words: 8.6 and
   6.4 seconds. The check of the lookup is still the one of the positions.
4. **A fault of my own test.** A helper that changes the last value of a list doubled
   the list instead, so three cases reported a problem with no fault in the script.
   Seen at the first run, and corrected.
5. **Three steps in the script, as in the engine.** Its first draft decoded each table
   as it met it. It now looks for every payload, then for a value that is no number, and
   decodes last: a file that is refused is refused before a weight is decoded.
6. **One file of the tests compiled twice.** The helper of the weights includes the
   helper of the configuration, which includes the helper of the words; the test
   included the last one again. Clippy refused it. The helper of the configuration now
   shows its copy: one existing test file changes by one word.
7. **A sentence of the page that no test could hold**: that the sign bits are not read
   at reading. It is now a sentence about the format: every bit is a weight, so there is
   nothing to check.
8. **Two figures of the page that no test held**: the 13,436,752 scales and the 123,904
   gains of the pinned model. V04 now counts them through the views.
9. **A figure of this record that I computed wrong**: the scales of one block of the
   pinned model. I first wrote 479,232; they are 393,216. Corrected before the first
   commit of this file.

## Found by the deliberate faults

Faults were put one at a time in a throwaway copy with its own build directory; the
[validation record](03-validation.md) lists them. The copy without a fault passes before and after
each series.

- **In the Rust code, a first series of 37 faults.** 35 made a scenario fail. Two
  changed nothing, and each showed a control that no file could reach:
  - *the bound of `block`.* The function refused a number past the last block before it
    looked for the tensors. The lookups already find nothing there, since the
    configuration refuses a file with a tensor of a block past the last. The bound was
    removed; V01 holds block 2 and the largest number.
  - *the length check of `over_walked_scales`.* It is only given the payload of a
    tensor, whose length the reader has checked. The check is kept, because the view
    relies on it not to read past its bytes, and a unit test of the 1-bit view now holds
    it, with the shapes that the constructor refuses and the one difference from the
    public constructor.
- **On the final tree, 39 faults**: each walk removed, the two walks exchanged, each
  order of the table changed, each part of each check of a value removed alone, each
  refusal named without its block, rows and columns exchanged, each pair of tensors of
  the same sizes exchanged in the lookups and in the accessors, each part of the writing
  of gains. All 39 make a test fail.
- **In the script, 42 faults**, each part of each control removed alone. All 42 make its
  test fail.
- **Not listed as a fault**: the script reads the record before it computes, so that a
  file that cannot be a record is refused at once. Reading it after changes no answer,
  only when the refusal comes.

## Deviations from the scope

- **Two Python files, not one**, for the limit of 200 lines: one writes the file, the
  other reads it back.
- **Three more claims than the acceptance table**, each held by a scenario: the same
  views from a file that stores its tensors in the opposite order (V01); a payload that
  ends exactly with the bytes given is whole (V03); the counts of scales and of gains of
  the pinned model (V04).
- **A unit test in the core**, the first one. The scope said one addition to the 1-bit
  view; its refusals cannot be reached by a scenario, so they are held where the
  function is.
- **One existing test helper changes by one word**: `mod words` becomes `pub mod words`
  in the helper of the configuration, so that the helper of the weights reads the same
  copy.
- **The bound of `block` is not in the code**, though the scope says that a number past
  the last block gives nothing. It still gives nothing, and V01 holds it.
- **One measure of time**, which the scope did not ask. It is on the page, as one
  measure on one machine.

## Review of pull request 22

The owner reviewed [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22) on 2026-12-26: one defect, in the Python
second writing, with its correction and the tests to add.

**The script could take all the memory.** Since the script was written, in `e304017`,
`--manifest` takes any manifest that the script of the configuration accepts, and
`lines()` then drew the file of that model and
decoded every weight, each held as a Python number. The manifest of the pinned model is
such a manifest: 1,720,028,160 values. Reproduced before the correction, as the review
gives it, with 48 MiB of address space (`ulimit -v 49152`): `MemoryError` while the
first table is drawn, after 50 seconds under Python 3.9.25 and 27 under 3.12.16.
Without a limit of memory the script would have gone on; that was not tried.

Corrected as the review writes it, in `cbafae1`: the constant
`MAX_ORACLE_VALUES = 2_000_000`, the sum of `math.prod(sizes)` over the tensors, and the
`require` with its words, `model exceeds oracle limit of 2000000 values`. It stands in
`lines()` after the configuration has given the tensors and before anything of the file
is asked for. The script is 191 lines long. The record of the small model, 60 lines, is
found again.

The tests came first, alone, in `e351646`, and gave 9 problems: locally under both
Pythons, and in [run 51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578) on both runners. Each thing that the review asks
for has its cases in [the test of the script](../../../scripts/tests/test_model_weights.py):

| Asked | Cases |
|---|---|
| the small model stays accepted | its 1,313,536 values, counted from the lines of its manifest; its record written again byte for byte, as before |
| the pinned model refused in words before any weight | its 1,720,028,160 values, counted the same way; the refusal, with the script stopped at the first text, byte or value that it would put in a file; through the command with 48 MiB, the refusal alone on the error stream |
| the bounds of the ceiling | a model of exactly 2,000,000 values, one block and 5,249 tokens, recorded whole: 34 lines, 8 tables and 5 gains; 128 values less, accepted; 128 and 256 values more, refused; the ceiling moved to the count of the small model and of the pinned one, accepted, then one value under each, refused; the constant itself |
| no file written on a refusal | `--write` to a path that does not exist, which is still absent; `--write` over an existing record, which keeps its bytes; `--check` |
| the limit documented | the [weights page](../../../docs/WEIGHTS.md), the [README of the record](../../../fixtures/weights/README.md) and the head of the script, in `c593c3f` |

The count of a model is written in the test from the lines of its manifest, another way
than the script counts it from the record of the configuration.

Of the same kind, in a commit of its own, `d0f5952`: a model far larger than the pinned
one. A manifest of 10^15 tokens is refused the same way; through the command with 48
MiB, the most tokens that the configuration lets through for an embedding width of 256,
2^55 − 1; one token more and the configuration refuses the table first,
`element count exceeds int64`. Nothing is held for each value before the refusal.

**Found by the first deliberate fault**, and corrected in `7c4ee4b`: a fault of my own
test. With the ceiling removed, the test did not list its problems: for the manifest of
10^15 tokens the script asked for the 8 bytes of each text of the list of tokens before
any payload, which the test did not stop, and the run ended on a memory error of
Python. The cases now stop the script at the first text of the directory as well. No
expected answer changed; without the ceiling the test reports 10 problems in one
assertion.

**Measured once**, on the development machine, two cores at low priority:

| | Python 3.9.25 | Python 3.12.16 |
|---|---|---|
| the pinned manifest with 48 MiB, before | `MemoryError` after 50 s | `MemoryError` after 27 s |
| the pinned manifest, after | refused in 1.1 s, 25 MiB at most | refused in 0.5 s, 28 MiB at most |
| least address space in which it is refused in words | 16 MiB | 32 MiB |
| the small model, no limit | 8.9 s, 56 MiB at most | 6.6 s, 58 MiB at most |
| a model of 2,000,000 values, no limit | 13 s, 73 MiB at most | 9.6 s, 74 MiB at most |
| the test of the script | 74 s, 69 s before the review | 62 s, 51 s before |

**Looked for and left as it is.**

- The ceiling counts values, as the review writes it. It is not a promise of bytes: with
  less memory than an accepted model needs, the script still ends on the memory error
  of Python. With 48 MiB the small model is recorded under Python 3.9.25 and not under
  3.12.16, which needs 64; a model at the ceiling needs 64 MiB under 3.9.25 and more
  under 3.12.16. The page says so. Whether the script should answer in words there, or
  the ceiling be lower, is the owner's.
- Other sizes of a manifest, tried once by hand with 48 MiB and not kept as cases:
  widths of 2^20 and 2^28 values, 2^20 and 2^30 heads, 1,000 blocks. Each is refused in
  words by the ceiling within a second and 23 MiB; a feed-forward of 2^40 values is
  refused by the configuration.
- The two other scripts that take a manifest, of the configuration and of the memory
  plan, draw nothing: they count, and check the plans of one head, which the limit of
  256 values of pull request 21 bounds.
- The script still prints `Weights of the small model` for any manifest.

## Review of pull request 23

The owner reviewed [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) on 2026-12-26, at `9276f5c`, and gave his word
for its merge into the feature branch, with three things to do before it. The beginning
of his message reached me cut: of the first point I read the instruction, which is to
replace one case of the test by the one that he writes.

**The case of `--check` for the pinned model held nothing.** It gave the committed
record to the script and then looked at another path, which a check never writes.
Replaced as the review writes it, in `8b13c68`:
`(BONSAI, "--check", record, RECORD.read_bytes())`. The script now checks a copy of the
record, and the copy must keep its bytes after the refusal.

Shown with two faults on a throwaway copy. A refused check that empties the record that
it checks: with the test as it was, the committed record of the copy is emptied, and
the test ends on a later assertion about another thing; with the case of the review,
the test reports `the record was written` and the committed record is not touched. The
second fault empties the record only when the ceiling refuses: the case of the review
is alone to report it.

Of the same kind, in a commit of its own, `71d5f95`: the case of a manifest far too
long with `--check` gave the committed record too, and looked at nothing after the
refusal. It checks the copy and requires its bytes; a difference is reported with the
other problems.

**The most tokens depend on the width.** I had written that 2^55 − 1 is the most
tokens that the configuration lets through. That holds for the embedding width of 256
of the small model, whose table of tokens then stays under 2^63 values. The owner
confirmed that a width of 128 lets 2^56 − 1 through. Found again here by hand: with a
width of 128, 2^56 − 1 tokens reach the ceiling and 2^56 are refused by the
configuration. `6c25fec` says `for an embedding width of 256` in the changelog, in this
record and in the comment of the test.

**Traceability.** The description of pull request 23 now starts with the sentence that
the review gives: it names the commit that brought the defect, `e304017`, and the
review of #22 at `fe5b72e`. The changelog and the delivery record name them too.

## Commands

```sh
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
python3 scripts/tests/test_model_weights.py
cargo test --locked --offline -p tacosgpu-core --lib --test weights
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_weights -- --ignored
```
