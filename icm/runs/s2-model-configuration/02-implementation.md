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

## Review of pull request 20

The owner reviewed the slice at `cc9b39f` and asked for a correction before merging. No
blocking fault was found in the Rust engine. Four defects were reproduced in the Python
validation, one P2 and three P3, and two remarks were given as optional. The correction
is on `correction/tg-005-model-configuration/pr-20`, cut from the feature at that commit.

The four points, each corrected as the review writes it:

- **The script wrote a configuration for a file that the reader refuses (P2).** With a
  feed-forward of 513 values and every tensor that holds it following, the table
  `ffn_down` has rows of 513 values. The reader of the engine refuses a row of a 1-bit
  table that is not a multiple of 128 values; the script wrote the 38 lines. The census
  now requires of each tensor fewer than 2^63 values and, of a 1-bit table, rows of
  whole blocks, the blocks that its values give and 18 bytes for each; of a gain, 4
  bytes for each value.
- **The size of a tensor was not checked (P3).** With 0 bytes, or 11 blocks, for the
  table of tokens of 256 x 5 values, `--check` found the 38 lines. The lines above
  refuse both.
- **The list of tokens was read by its count alone (P3).** `STRING:5` and
  `STRING:5:0:00000000` were read as five tokens. The list is now four fields, with a
  checksum of 8 hexadecimal digits and at least 8 bytes for each text: the length that
  is stored before it.
- **A later field replaced the declared type (P3).** In the parser that the memory
  script and this one share, a tensor declared `F32` was judged as a 1-bit table when a
  field `kind=Q1_0` followed. The defect was there since the memory plan. A tensor line
  that gives `kind`, `bytes` or `dims` after its sixth field is refused, by both scripts.

The two optional remarks, both done:

- **The search for an unread key.** It walked every pair and read every value: for the
  pinned file, the 303,056 texts of the two lists of the tokenizer, once more after the
  reader had checked them. It now takes the names from the index that the reader
  already keeps, reads no value, and gives the same refusal: the place in the file of
  the first such pair. The index is kept by name, so R03 first gained two cases where
  the first unread key by name is not the first of the file; the change came after
  them. The new function, `first_pair_where`, is visible inside the crate only.
- **A limit for the script.** Its exact checks of the tables of the positions cost a
  time that grows fast with the values of a head. The script now refuses a head of
  over 256 values before it computes anything: twice the head of the pinned model. It
  is a limit of this tool; the engine has none. The value of 256 is mine, taken from
  the times measured here, and is left to the owner.

Additions of the same kind, each in a commit of its own:

- **A field after the sixth given twice.** The fields after the sixth are read into a
  table, where a second `blocks=` replaced the first: with the blocks now compared with
  the values, a line `blocks=11 blocks=10` passed for 10 blocks. Refused by both
  scripts.
- **The header line.** The script read nothing of it. A version that the reader
  refuses, a count of pairs or of tensors that the lines do not hold, bytes that do not
  add up, a second header line and a field given twice each gave the 38 lines. The
  script now requires one header line, each of its fields once, version 3, and the
  three counts. The memory script already required the bytes.
- **The rule of the reader, shown by the reader.** What the script now requires is
  that a file be one that the reader accepts. R04 holds that second half: the small
  model with its width, its feed-forward or the values of a head moved off a multiple
  of 128, the keys and every tensor following, has no directory that the reader
  accepts; moved to another multiple of 128, it is the configuration of another model.
  The scenario gained a line for it.
- **Models that the test writes.** The test of the script now writes the manifest of a
  model from its figures, apart from the script, and holds it equal to the small
  manifest that is kept. It gives the script 216 models whose rows are whole blocks,
  which must be accepted, and the same 216 with one row off a multiple of 128, which
  must be refused by naming that row: the counts that the review gives.
- **The edges.** A table of 2^63 values is refused and one row less is counted. A list
  of five empty texts, 40 bytes, is read, and so is the largest size that a file can
  state. A head of 256 values is written and one of 258 refused.

The source of the crate changes in three files, for the search alone: no check of the
engine is added or removed, and no fixture changes. The two records, 38 lines each, are
the committed ones.

**Two faults of mine, corrected in the open.**

- The first commit of tests, `088e448`, reported "a record was written for a
  feed-forward of 513 values" whatever the script did: a record left by an earlier part
  of the test was still there. After the first correction, 19 problems were counted
  where 18 were left. `e9c1517` removes that record before the case.
- `5ff5983` made the test stop at the first long head that is not refused, and gave as
  its reason that the plans of a long head take minutes. That was wrong. Measured
  afterwards, the time of the script is in the exact checks of its tables, which that
  part of the test does not run: its four heads take under a hundredth of a second
  each. `1647433` takes the change back, so that each head is reported.

**Found by the deliberate faults.** Once the header line was compared with the lines, a
size wrong alone was refused twice: by the census, which names the tensor, and by the
bytes that no longer add up. With the bytes not checked the test still failed, but only
on the name of the refusal. `8bd2eb1` adds three cases where the header follows the
wrong size: there the census alone refuses. No fault was left uncaught.

**Why it was not seen.** The census compared the type and the dimensions of each tensor
with the keys and read nothing else of a line. I had met the rule of the rows while
writing the Rust tests, where a swap on the table of tokens was refused by the reader
before the configuration saw it, and did not carry it to the script. Every manifest of
the test was one of the two kept manifests altered at one place, where sizes that
follow each other cannot be tried; the faults of the series each removed a control that
existed. What a manifest states and no control read was not looked for. The test now
writes whole models, and a manifest that describes a file that the reader refuses is a
case to try for each thing that a manifest states.

**Looked for and left as it is.**

- The position of each tensor, and in the header line the alignment, the place of the
  data and the length of the file, are read by no script. The small manifest describes
  no file: its positions are zero.
- The bytes and the dimensions of a tensor are read as Python reads a whole number:
  `+180`, `1_80` and `0180` are 180. Closing it belongs to the shared parser, in a file
  that is 199 lines long.
- A field of a tensor or of the header that has no `=` stops the shared parser with an
  error of Python: no record is written, and the message is not one of the script.
- The memory script reads the list of tokens with its own, lighter check, and the
  header for the bytes alone. Its figures do not change, and it is not the script that
  the review names.
- In the reader, the one lookup of the list of tokens still walks its texts: 9.1 ms of
  the 9.4 ms that a configuration takes here. It belongs to the reader, merged long ago.
- Nothing was measured on an ARM machine: none is at hand. See the validation record.

Figures in the [validation record](03-validation.md), section "Review of pull request 20".

## Review of pull request 21

The owner reviewed [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21) on 2026-12-25: one defect in the script, and two things
to finish before the merge.

**The manifest was opened twice.** `lines()` read the file for its pairs and its
tensors, computed the two plans and the census, then read the file again for its header
line. A file replaced between the two readings gave the lines of one version and the
header of another. Reproduced before the correction, under Python 3.9.25 and 3.12.16,
with the case of the review: a first version that states version 2, replaced as soon as
it is opened by a second that gives 1,020 bytes to a gain of 256 values. Each alone is
refused, `header: version is not 3` and `output_norm.weight: invalid byte count`.
Together they gave the 38 lines of the small model, and the file was opened twice.

Corrected as the review writes it, in `0ff0011`: `lines()` reads the file once and gives
its lines to `read_manifest(path, *, lines=None)`, then to `header_counts`.
`model_memory.py` stays 199 lines long and `model_configuration.py` is 177. The memory
script calls `read_manifest(path)` as before: it opened its manifest once and still
does. Both records are found again.

The test came first, alone, in `822487c`. It replaces the file as soon as it is opened
and counts the openings, then requires the answer that the first version gets alone,
and one opening: for the replaced manifest, and for the small manifest as it is, read
to its last line. `0999681` makes the helper of the test, which does what the script
does of a manifest before its tables, follow the one reading; no case and no expected
answer changes. `e2478ee` says it in the [configuration page](../../../docs/CONFIGURATION.md).

Of the same kind, in a commit of its own, `04c00b7`: an empty file replaced by the small
manifest answers as an empty file. It holds the words `lines is None` of the
correction: a parser that read the file again when it is given no line opens it twice,
and no other case of the test sees it.

**Before the merge.** The review asks that #21 be named in the TODO, the changelog and
the ICM, and that rows R03 and R04 of the BDD matrix point to the run of their new
cases. The records of `efcd4f3` named pull request 21 in each of them and pointed the
two rows to run 51833426965. The commit that adds this section names #21 with this
review in each, and points the two rows to the run of `04c00b7`, the last commit that
changes code or a test.

**Looked for and left as it is.** I looked for another file that a script opens more
than once. The memory script and the three oracles of TG-004 read each of their files
once. Two merged tools, outside this slice, do not, and are left to the owner:
`scripts/model_reference.py`, which writes the manifest of the real file, looks at the
model three times, for its directory through gguf-py, for its hash and for its length;
`scripts/reference_outputs.py` reads the logits of a run for their values and again for
their digest, and hashes the model after the reference runtime has read it. Both run
only where the real file is, and their lines are compared with committed ones.

## Commands

```sh
python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv \
  --check fixtures/configuration/small_model.tsv
python3 scripts/tests/test_model_configuration.py
cargo test --locked --offline -p tacosgpu-core --test configuration
```
