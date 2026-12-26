# TG-005 delivery — the weights of a model, as the views that the operators read

Branch `feature/tg-005-model-weights`, cut from `main` at `0ca192e`, proposed as
[pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22). Not merged at this commit.

| Commit | Content |
|---|---|
| `d72007b` | records of the merge of pull requests 21 and 20 |
| `5a02c96` | scope of the slice |
| `e304017` | the second writing in Python: the file of the small model, its record, its test |
| `4aa0efe` | the weights: `ModelWeights`, `BlockWeights`, `Gains`, two refusals, one function of the 1-bit view kept inside the crate |
| `12ec94d` | scenarios V01 to V04 and their tests |
| `bf986fc` | CI reproduces the record; the real-model workflow runs V04 on the pinned file |
| `9539267` | V04 counts the scales and the gains of the pinned file |
| `f374b3a` | the weights page and the status documents |
| `620529b` | a bound of `block` that no file could reach, removed |
| `96c9b6e` | a unit test holds the refusals of the view built inside the crate |
| `78eecb4` | one measure of time on the page; the count of tests as WebAssembly |
| `e6f580a` | implementation and validation records |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture: the tested tree is the one of `78eecb4`.

## Evidence

[Validation record](03-validation.md). On `78eecb4`:

- Scenarios V01 to V03 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, in runs [51868781586](https://github.com/jeremienunez/tacosGPU/actions/runs/51868781586) and [51868867030](https://github.com/jeremienunez/tacosGPU/actions/runs/51868867030), six jobs each. The Python
  script writes the same 60 lines of the record on both Linux runners.
- V04 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 51868866991](https://github.com/jeremienunez/tacosGPU/actions/runs/51868866991): 197 tables and 113 gains, every weight packed again and every gain
  with the checksum of the reference manifest, 242,357,152 bytes. Asked to run without
  the file, it fails.
- 39 deliberate faults in the Rust code, one at a time: each makes a test fail.
- 42 deliberate faults in the script: each makes its test fail.
- The finite extremes of a scale and of a gain are accepted on both sides, and the
  values that are no number refused on both, in the same places.

## Status updates

- [TODO](../../../TODO.md): the box of the second slice is ticked, with its evidence; the third
  slice is the next one.
- [BDD matrix](../../../docs/BDD.md): rows V01 to V04, passed, with their runs, and a paragraph of
  evidence. 61 mapped tests, 12 planned, 73 in total.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run.
- The [README](../../../README.md), the [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the
  [configuration page](../../../docs/CONFIGURATION.md) came with the page, in `f374b3a` and `78eecb4`.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the pull
  request: two slices where the TODO had one; every weight checked at reading; a cut
  file refused before its weights are walked; finite but unlikely values accepted;
  weights that keep their configuration and cannot be written by hand; gains written
  into a row of the caller; two more refusals in the type of the memory plan; a block
  found again each time it is asked; the small file not committed; no new script that
  reads the real file. Three more came with the work:
  - the bound of `block` is removed, since no file could reach it;
  - the core has its first unit test, for a function that no scenario can reach;
  - one measure of time is on the page, as one run on one machine.
- Not covered: nothing is computed with a table through its view; the row that receives
  the gains is not in the memory plan; one real file; no comparison with the reference
  runtime; no speed on a device; no browser. See the limits of the
  [validation record](03-validation.md).
- Still open from earlier slices: the second writing of the positions rounds the size
  of a head twice, in three places; the value of 256 for the limit of the script of the
  configuration; two merged tools that look at a file more than once,
  `scripts/model_reference.py` and `scripts/reference_outputs.py`.

## Correction of pull request 22

The owner reviewed pull request 22 (#22) at `fe5b72e`: the Python script of the weights
took any manifest that the configuration accepts, and the manifest of the pinned model
made it draw weights until the memory was exhausted. The correction is on
`correction/tg-005-model-weights/pr-22`, cut from the feature branch at that commit and
proposed as [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) into the feature branch. Not merged: merging is the
owner's decision.

| Commit | Content |
|---|---|
| `e351646` | the cases of the review, tests alone |
| `cbafae1` | the ceiling of 2,000,000 values, as the review writes it |
| `d0f5952` | of the same kind: a model far larger than the pinned one |
| `c593c3f` | the limit in the weights page, the README of the record and the script |
| `7c4ee4b` | a fault of my test, found by the first deliberate fault: the script is stopped at the first byte of a file |

The commit that adds this section carries the records: the three ICM records and their
gates, the TODO, the changelog and the active item. It changes no code, test, workflow
or fixture: the tested tree is the one of `7c4ee4b`.

Evidence: [validation record](03-validation.md), section "Review of pull request 22". The tests
failed before the correction in [run 51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578), with 9 problems on both runners.
Runs [51937247977](https://github.com/jeremienunez/tacosGPU/actions/runs/51937247977) and [51937254079](https://github.com/jeremienunez/tacosGPU/actions/runs/51937254079) passed on `7c4ee4b`, six jobs each. 17 faults in
the corrected script, one at a time on a throwaway copy, each make the test fail. The
record of the small model, 60 lines, is the committed one. No Rust code, no scenario
and no workflow changes; the workflow of the real model does not read this script and
did not run.

Left to the owner:

- the ceiling counts values, as the review writes it, not bytes: with less memory than
  an accepted model needs, up to 74 MiB at the ceiling, the script still ends on the
  memory error of Python. Whether it should answer in words there, or the ceiling be
  lower, is his;
- a commit of the same kind that can be refused apart, `d0f5952`;
- what was seen and left: the script prints `Weights of the small model` for any
  manifest. See the [implementation record](02-implementation.md#review-of-pull-request-22).

## Next action

Once pull request 23 is merged into the feature branch on the owner's word, run the
validations of pull request 22 again there. Once pull request 22 is merged, cut
`feature/tg-005-block` from `main` and scope the third slice of TG-005: one block on one token, with the product of a table through its
view and a second writing of that product in Python.
