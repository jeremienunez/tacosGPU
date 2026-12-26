# TG-005 delivery — the configuration of a model, read from its file

Branch `feature/tg-005-model-configuration`, cut from `main` at `9c958b6`, proposed as
[pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20). Merged into `main` as `0ca192e`: see "Merged" below.

| Commit | Content |
|---|---|
| `1246631` | records of the merge of pull requests 19 and 18 |
| `c8f0ff6` | scope of the slice |
| `41fd184` | the memory plan reads its declared figures apart from the check of its tensors |
| `4794588` | the second writing in Python, its test, the two records and the manifest of the small model |
| `e070181` | the configuration: the keys, the table of 13 sorts of tensors, the census, five refusals |
| `884ff38` | scenarios R01 to R05 and their tests |
| `bab435f` | CI reproduces the two records; the real-model workflow runs R05 on the pinned file |
| `8d81e36` | the configuration page and the status documents |
| `ce47318` | implementation and validation records |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture: the tested tree is the one of `8d81e36`.

## Evidence

[Validation record](03-validation.md). On `8d81e36`:

- Scenarios R01 to R04 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, in runs [51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369) and [51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727), six jobs each. The Python
  script writes the same 38 lines of both records on both Linux runners.
- R05 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743): the 10 lines of its record, 32 pairs and 310 tensors, read up to
  byte 5,945,120. Asked to run without the file, it fails.
- 67 deliberate faults in the Rust code, one at a time: 66 make a scenario fail on a
  64-bit machine; the last one changes nothing there, as the scenario says, and makes
  R03 fail as 32-bit WebAssembly.
- 53 deliberate faults in the script: 52 make its test fail; the last one changes
  nothing and is listed as such, with the value aimed at it.
- Eight values at an edge that both writings accept, on both models: the 16 records
  that the script writes are found line for line by the crate, in a one-time run.

## Status updates

- [TODO](../../../TODO.md): TG-005 has its own section; the box of the first slice is ticked,
  with its evidence, and three slices are listed after it.
- [BDD matrix](../../../docs/BDD.md): rows R01 to R05, passed, and a paragraph of evidence.
  57 mapped tests, 12 planned, 69 in total.
- [README](../../../README.md): the row of the scenarios names the three that need the real
  model; 59 tests as WASM32.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run.
- The [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the row of
  status of the README came with the page, in `8d81e36`.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the pull
  request: every key required; only the `yarn` extension; a key of the `qwen3.` or
  `prism.` family that is not read refused; a tensor that is not read, or stored
  otherwise, refused; the figures of a configuration not writable by hand; five more
  refusals in the type of the memory plan; the tensors judged after the keys; the two
  plans decide what they accept; the pinned figures tested twice. Two more came with
  the work:
  - the script refuses a frequency base one float over 1 with an extension, which the
    crate reads: the [limit of the oracle of the positions](../../../docs/POSITIONS.md#limits), stated in the
    [configuration page](../../../docs/CONFIGURATION.md) and held by both tests;
  - R05 also requires that the memory plan reads the same seven figures in the real
    directory.
- Not covered: nothing is computed with a configuration yet; no weight is read; one
  real file; no comparison with the reference runtime; no speed; no browser; no device.
  See the limits of the [validation record](03-validation.md).
- Still open from earlier slices: the second writing of the positions rounds the size
  of a head twice, in three places.

## Correction of pull request 20

The owner reviewed pull request 20 at `cc9b39f`: no blocking fault in the Rust engine,
one P2 and three P3 in the Python validation, two optional remarks. The correction is on
`correction/tg-005-model-configuration/pr-20`, cut from the feature branch at that
commit and proposed as [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) into the feature branch, and merged there as `62140a2`
after the owner's review of it.

| Commit | Content |
|---|---|
| `088e448` | the cases of the review, tests alone |
| `9613bbb` | the type, the size or the dimensions of a tensor given twice, tests alone |
| `2901c47` | the census requires of each tensor the size that its dimensions fix |
| `e9c1517` | a fault of the first tests: the record that an earlier case had left |
| `8ba7af6` | the list of tokens: four fields, a checksum, 8 bytes for each text |
| `b3d4dcf` | a tensor line that gives its type, its size or its dimensions twice is refused |
| `612203e` | of the same kind: a field after the sixth given twice is refused |
| `8e01ccc` | R04: a row of a 1-bit table off a multiple of 128 gives no directory |
| `aef53f5` | R03: the unread key that is refused is the first of the file |
| `3095c37` | optional remark: the unread key is looked for in the index of keys |
| `860a1b9` | optional remark: a head of over 256 values gets no record |
| `ab7ad47` | the configuration page |
| `5ff5983` | the test stops at the first long head that is not refused |
| `790bf43` | rows R03 and R04 of the BDD matrix |
| `a59283c` | of the same kind: the header line of a manifest, tests alone |
| `86da647` | the header line counts what the other lines hold |
| `036b5cc` | the page: the header line, and what the script still does not read |
| `8bd2eb1` | three cases: a wrong size that the header line follows |
| `1647433` | takes `5ff5983` back: its reason was wrong, each long head is reported |

The commit that adds this section carries the records: the three ICM records and their
gates, the TODO, the changelog, the BDD matrix and the active item. It changes no code,
test, workflow or fixture: the tested tree is the one of `1647433`. Since `036b5cc`,
where the local run was made, one test alone changed.

Evidence: [validation record](03-validation.md), section "Review of pull request 20". The
tests failed before the corrections in runs [51822607158](https://github.com/jeremienunez/tacosGPU/actions/runs/51822607158), [51822665402](https://github.com/jeremienunez/tacosGPU/actions/runs/51822665402) and
[51826892860](https://github.com/jeremienunez/tacosGPU/actions/runs/51826892860). Runs [51833421751](https://github.com/jeremienunez/tacosGPU/actions/runs/51833421751) and [51833426965](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426965) passed on `1647433`, six jobs
each, and [run 51833426918](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426918) passed on the real file on both architectures. Of
the 216 models that the review counts, each is accepted with rows of whole blocks and
refused with one row off. 41 faults in the corrected scripts and 9 in the Rust code,
one at a time on throwaway copies, each make a test fail. The two records, 38 lines
each, are the committed ones, and no check of the engine is added or removed.

Left to the owner:

- the limit of 256 values in a head for the script: the value is mine;
- the header line of a manifest, which the review does not name and which the script
  now compares with the lines;
- `first_pair_where` in the reader, kept inside the crate;
- what was seen and left: the positions of the tensors and three fields of the header
  line are read by no script; the bytes and the dimensions of a tensor are read as
  Python reads a number, `+180` for 180; a field without `=` stops the parser on an
  error of Python; the memory script keeps its own lighter reading of the list of
  tokens; the lookup of the list of tokens in the reader, 9.1 ms here; no measurement
  on an ARM device. See the [implementation record](02-implementation.md#review-of-pull-request-20).

## Review of pull request 21

The owner reviewed pull request 21 (#21) on 2026-12-25 and gave his word for its merge
into the feature branch, with three things to do before it: the manifest read once, #21
named in the TODO, the changelog and the ICM, and rows R03 and R04 of the BDD matrix
pointed to the run of their new cases. On the same branch, in the same pull request:

| Commit | Content |
|---|---|
| `efcd4f3` | the records of the correction of pull request 20 |
| `822487c` | a manifest replaced between two readings, test alone |
| `0ff0011` | the manifest is read once, as the review writes it |
| `0999681` | the helper of the test follows the one reading |
| `e2478ee` | the configuration page: the manifest is opened once |
| `04c00b7` | of the same kind: lines that are given are the ones read, even when there is none |

The commit that adds this section carries the records and changes no code, test,
workflow or fixture: the tested tree is the one of `04c00b7`.

Evidence: [validation record](03-validation.md), section "Review of pull request 21". The
test failed before the correction in runs [51849199203](https://github.com/jeremienunez/tacosGPU/actions/runs/51849199203) and [51849203331](https://github.com/jeremienunez/tacosGPU/actions/runs/51849203331). Runs
[51849991774](https://github.com/jeremienunez/tacosGPU/actions/runs/51849991774) and [51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450) passed with six jobs each, and [run 51849995443](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995443) passed on
the real file on both architectures. Four faults in the correction, one at a time on a
throwaway copy, each make the test fail. Both records are the committed ones.

Merged after this commit, as `62140a2`. Left to the owner: two merged tools outside this slice,
`scripts/model_reference.py` and `scripts/reference_outputs.py`, look at a file more
than once. See the [implementation record](02-implementation.md#review-of-pull-request-21).

## Merged, 2026-12-25

- [Pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21) into the feature branch: merge commit `62140a2`, on the owner's
  word. The validations of pull request 20 passed again there: [validation record](03-validation.md),
  section "After the merge of the correction".
- [Pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20) (#20) into `main`: merge commit `0ca192e`, by the owner, without a
  remark. CI on `main`: [run 51859772440](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772440), six jobs passed, and [run 51859772486](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772486)
  on the real file.

The decisions listed for the owner stay as delivered.

## Next action

On `feature/tg-005-model-weights`, scope the second slice of TG-005: the weights of the
file, as the views of its tables and gains that the operators read. One block on one
token follows, in a slice of its own.
