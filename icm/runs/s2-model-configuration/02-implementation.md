# TG-005 implementation — the configuration of a model, read from its file

Branch `feature/tg-005-model-configuration`, cut from `main` at `9c958b6`.

## Changed

- [model/](../../../crates/tacosgpu-core/src/model/), a new folder of five files: `ModelConfiguration`, read once
  from a directory; the keys that are read and the refusal of a key that is not; the
  table of the 13 sorts of tensors; the census that finds each of them in the directory
  and refuses any other.
- [memory/](../../../crates/tacosgpu-core/src/memory/): `ModelShape::read` is now two steps, the figures that the
  keys declare and the check of its tensors, so that the configuration reads the same
  seven figures with the same code. What it returns and refuses is unchanged. The name
  of a tensor of a block, `BlockName`, becomes visible inside the crate. `ModelRefusal`
  gains five variants: `UnsupportedScaling`, `UnknownKey`, `KeysDisagree`,
  `TensorStorage`, `UnknownTensor`.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) exports `ModelConfiguration`. No dependency, no `unsafe`, no
  allocation; the core stays `no_std`. The reader, the operators, the positions and the
  attention are untouched.
- The second writing, in Python, with no code of the crate:
  [model_configuration.py](../../../scripts/model_configuration.py) (the keys, the two plans, the lines of a record,
  `--write` or `--check`) and [model_census.py](../../../scripts/model_census.py) (the table of tensors and the
  census). They reuse the reading of a manifest of the memory script and the second
  writings and exact checks of the oracles of the attention and of the positions.
  [Its test](../../../scripts/tests/test_model_configuration.py) alters a manifest or a record at one place, 285 + 3 + 40
  times.
- Two records and a manifest: [configuration.tsv](../../../fixtures/bonsai-1.7b/configuration.tsv) for the pinned model, and in
  [fixtures/configuration/](../../../fixtures/configuration/README.md) the manifest of a small model, kept by hand, and its
  record.
- [tests/configuration.rs](../../../crates/tacosgpu-core/tests/configuration.rs): four tests for [R01 to R04](../../../features/configuration.feature).
  [tests/model_configuration.rs](../../../crates/tacosgpu-core/tests/model_configuration.rs): R05, on the real file. Both read a record
  through [configuration_record.rs](../../../crates/tacosgpu-core/tests/support/configuration_record.rs), which builds the directory that a record
  describes and writes the lines of a configuration.
- [ci.yml](../../../.github/workflows/ci.yml): three steps in the `test` job, on both Linux runners: the two
  records reproduced, then the test of the script. [model.yml](../../../.github/workflows/model.yml): the record
  reproduced from the manifest that the workflow has just rebuilt, R05 required to fail
  without the file, then R05 on the file; the workflow also starts when the new folder,
  the new test or the two scripts change.
- [Configuration page](../../../docs/CONFIGURATION.md): each key, each tensor, each refusal and its order,
  what is not judged, limits.

## Design

- **Read before coding.** What the reference runtime reads for this architecture, and
  what it does with an absent key or an extra tensor, was read in its pinned source, as
  the [scope](01-scope.md) lists. The decisions are those of the [scope gate](01-scope.check.md).
- **Keys first, tensors last.** `read` takes the seven figures of the memory plan with
  the memory plan's own code, then the keys that it adds, then looks for a key that is
  not read, then builds the two plans, then walks the tensors. A file with several
  faults names the first one in that order, and the order is in the page.
- **The two constructors decide.** `GroupedAttention::new` and `RotaryPositions::new`
  are called as they are. Their refusals are turned into the key at fault: no count is
  zero at that point, so a shape that the attention refuses is heads that do not
  divide; the trained context is not zero, so a shape that the positions refuse is an
  odd head.
- **The epsilon has no constructor.** Its rule is written here and is the one of the
  normalization: a number of zero or more. R03 gives nine words to both and requires
  that they agree on each.
- **A table of 13 sorts**, built from the configuration: a name, how it is stored, its
  dimensions in the order of the file. The census is three loops over it: the two
  tensors outside the blocks, each block in turn, then every tensor of the directory,
  which must be one of the table.
- **The walk is bounded by the directory.** An absent tensor ends it, so a file that
  declares 4,294,967,295 blocks and holds two is refused at the first tensor of the
  third.
- **A name of a block is read as the reference runtime writes it.** `blk.`, a number
  without a sign and without a zero in front, a dot, a name of the table. Anything else
  is a tensor that is not read.
- **A record, and two models.** The Python script writes for a model its keys, its
  sorts of tensors and what its configuration must give. The Rust tests build a
  directory from the first two and must find the rest. The pinned model has 2048 in
  four places; the small model has a different size in each, so the table of the crate
  is compared with a table that was written apart, on sizes that tell the dimensions
  apart.
- **The words of the plans go through the exact checks** of the earlier oracles before
  they are written: the scale, the step, the slower speed, the pairs, the magnitude and
  every entry of the five tables.

## Found while writing

Found by reading each claim against a test, before the faults below were tried.

1. **A sentence of the code was wrong.** The documentation of `ModelRefusal` said that
   the configuration gives every refusal. It never gives `ContextOutOfRange`.
2. **Four faults in the first draft of the Rust tests**, corrected before the first
   compilation: an alteration that did nothing; two dimensions swapped on the table of
   tokens, which the reader refuses before the configuration sees it, since a row of a
   1-bit table is a multiple of 128 and the small model has 5 tokens; a "first dimension
   wrong alone" that changed the number of dimensions; one of the three largest floats
   missing among the refused factors. The swap is now tried where a row can be that
   long, and the test counts 14 such places.
3. **A file over 200 lines.** The script was 215 lines: the table of tensors and the
   census moved to a file of their own.
4. **A part of a control without a refusal of its own.** The script requires that the
   tokens are an `ARRAY` and that its elements are texts. No case had a text in place of
   the list. Added.
5. **A part that a later one implies.** The crate required that the number of a block
   is not empty before reading it as a number; reading it refuses an empty text. The
   part was removed, and the test holds `blk..attn_q.weight`.
6. **A line of a scenario said too much.** R04 said that each figure of the keys is held
   by a tensor. The trained context is held by none. The line now names the seven sizes
   that the keys give to the tensors, and the test holds each.
7. **Four sentences of the page claimed what no test shows**: that a file can be judged
   before it is fetched; the sizes of a larger Qwen3, recalled and not read; that the
   reference runtime never writes a zero in front of a block number; that a file of
   another size would be read. Removed or replaced by what a test holds.
8. **The accepted edges were not tried in the script.** The Rust tests accept an epsilon
   of zero, of negative zero, the smallest and the largest floats, a base one float over
   1 and a factor of 1; the test of the script only refused. Eight edges are now written
   by the script. One is not: with an extension, a base one float over 1 is refused by
   the exact check of the plan of the positions, the [limit that its page states](../../../docs/POSITIONS.md#limits). The
   crate reads such a file. The page of the configuration says so, and both tests hold
   that base.
9. **My own addition was wrong once.** The eight edges were first written with a key
   name that the record does not hold, so the test failed without any fault. It was seen
   at the first run of the faults below, on the copy without a fault, and corrected.

## Found by the deliberate faults

Faults were put one at a time in a throwaway copy with its own build directory; the
[validation record](03-validation.md) lists them.

- **In the Rust code, 67 faults**: each check removed, each part of a compound check
  removed alone, each pair of steps swapped, each refusal given another name, each
  dimension of the table taken for another. 66 make a test fail on a 64-bit machine. The
  last one, an overflow reported as heads that do not divide, changes nothing there, as
  the scenario says: a 64-bit machine counts that row. It makes R03 fail as 32-bit
  WebAssembly. No fault was left uncaught and no test was added.
- **Queries as wide as the model, and an output projection with its dimensions
  swapped**, pass R02 and fail R01: the pinned model does not tell these dimensions
  apart and the small model does.
- **In the script, 53 faults**, each part of each control removed alone. 52 make its
  test fail. The last one changes nothing and is listed as such: a block number of any
  length in place of 10 digits at most. A number of more digits is past every count of
  blocks, which is under 2^32, so the comparison with the number of blocks refuses it;
  the test aims a number of 20 digits at it.
- **A fault of the tool, not of the code.** A first run of the faults in the script was
  wrong in places: Python kept the compiled form of a faulty file when the file was put
  back within the same second with the same size, so the next run read the fault before.
  The copy without a fault failed, which showed it. The tool now keeps no compiled file,
  and the 53 faults were run again from the start.

## Deviations from the scope

- **Two more files than the scope names**: the manifest of the small model and its
  record, in `fixtures/configuration/`, and a `--manifest` argument of the script to
  read it. The scope describes the small model and gives its expected words; it did not
  say where it is kept. Its record is written by the script, as the pinned one is.
- **Two Python files, not one**, for the limit of 200 lines.
- **The script refuses a base that the crate accepts**, in the one case above. The scope
  did not foresee it. Nothing is hidden by it: no line is written for such a base, and
  the limit is the one that the positions already state.
- **R05 also requires** that the memory plan reads the same seven figures in the real
  directory, which the scope asks of R01 only.

## Commands

```sh
python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv \
  --check fixtures/configuration/small_model.tsv
python3 scripts/tests/test_model_configuration.py
cargo test --locked --offline -p tacosgpu-core --test configuration
```
