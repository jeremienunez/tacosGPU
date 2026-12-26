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

## Commands

```sh
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
python3 scripts/tests/test_model_weights.py
cargo test --locked --offline -p tacosgpu-core --lib --test weights
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_weights -- --ignored
```
