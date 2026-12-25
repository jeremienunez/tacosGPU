# TG-004 delivery — the grouped-query attention

Branch `feature/tg-004-attention`, cut from `main` at `a8f4606`, proposed as
[pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18). Merged into `main` as `9c958b6`: see "Merged" below.

| Commit | Content |
|---|---|
| `92e7aa5` | records of the merge of pull requests 17 and 16 |
| `e04634e` | scope of the slice |
| `8c77a26` | the Python oracle, its test, the fixture of 54 lines and the two CI steps |
| `e726bf7` | the shape of the heads, the shares of one head and the attention; C01 to C06 |
| `04556dc` | the attention page and the status documents |
| `f5ebccd` | implementation record and local validation |

The commit that adds this record carries the CI section of the validation record, its
gate and the status updates below.

## Evidence

[Validation record](03-validation.md). Scenarios C01 to C06 pass on x86-64, on native
ARM64, as WASM32 under Node.js and with Rust 1.81, in runs [51788325038](https://github.com/jeremienunez/tacosGPU/actions/runs/51788325038) and
[51788412675](https://github.com/jeremienunez/tacosGPU/actions/runs/51788412675) on `f5ebccd`. The expected words come from a Python oracle that shares no
code with the crate, requires each word to be the one that the same operations give on
fractions, and writes the same fixture on both Linux runners. The 88 deliberate faults
in the Rust code and the fixture each make a scenario fail. The 103 faults in the
second writing, the exact checks and the program each make the test of the oracle
fail. Of 16,466 inputs at the edges, no right result is refused by an exact check.

## Status updates

- [TODO](../../../TODO.md): the box of the third slice is ticked, with its evidence.
- [BDD matrix](../../../docs/BDD.md): rows C01 to C06, passed on x86-64, ARM64 and WASM32,
  and a paragraph of evidence. 52 mapped tests, 12 planned, 64 in total.
- [Context map](../../../CONTEXT.md): one row for the attention.
- [Development notes](../../../docs/DEVELOPMENT.md): one decision, two commands, the next issue.
- [README](../../../README.md): one row of status, the page and the scenarios in the lists,
  55 tests as WASM32.
- [Changelog](../../../CHANGELOG.md): a new entry on top.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the
  pull request: the scalar code of the reference runtime as the definition; a token
  sees the rows that the caller gives; one token at a time; the softmax and the square
  root of the first slice; the shares of one head public; every given value finite,
  also in a head that a call does not read; three steps of a block chained in one
  scenario; the word required by the oracle beside the distances. Two more came with
  the work:
  - past 16,777,216 values in a head the oracle requires the word of the scale and no
    distance, as the page states it;
  - the exponentials and the normalization keep the checks of the first slice, which
    are distances and not words: a fault of one word made the same way in the second
    writing and in an exact check is stopped by the fixture of the first slice only.
- Not covered: a model file, the reference runtime on real activations, its vector
  code, speed, a browser, a device. See the limits of the [validation record](03-validation.md).

## Correction of pull request 18

The owner reviewed pull request 18 at `618ab92`: one P2 and two P3. The correction is on
`correction/tg-004-attention/pr-18`, cut from the feature branch at that commit and
proposed as [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19) into the feature branch, and merged there as `9309be4`.

| Commit | Content |
|---|---|
| `3987fc7` | the two regression tests of the review, alone |
| `664f898` | CI prints the version of Python in the test job |
| `d03b207` | the test of the mask adds the exponentials one by one |
| `8c8a40e` | the second writing rounds the size of a head once |
| `5783332` | the page: the mask gives the same words only for finite scores |
| `3591d6e` | the sentence of the page in the test: a hidden score of plus infinity |
| `8c37580` | each part of the rounding, on ten heads and 480 around half way |
| `208d17d` | the regression of the mask bites on every Python |
| `227831d` | C01: the head of the review on 64-bit machines |
| `6993a8d` | the page: the size of a head is rounded once |

The commit that adds this section carries the records: both ICM records and their
gates, the TODO, the changelog, the BDD matrix and the active item.

Evidence: [validation record](03-validation.md), section "Review of pull request 18". The
regression tests failed in [run 51798497248](https://github.com/jeremienunez/tacosGPU/actions/runs/51798497248) before the corrections. Runs
[51802533036](https://github.com/jeremienunez/tacosGPU/actions/runs/51802533036) and [51802952428](https://github.com/jeremienunez/tacosGPU/actions/runs/51802952428) passed on `227831d`, six jobs each. The 15 faults put
in the corrected Python code fail the test under Python 3.9.25 and 3.12.16, and the
fault put in the crate fails C01. Of 52,289 sizes of a head up to 64 bits, the exact
check refuses none from the corrected second writing. The fixture, 54 lines, and the
source of the crate are unchanged.

Left to the owner: the second writing of the positions rounds the size of a head the
same way. It changes nothing that the oracle writes or that a test reads, and belongs
to the slice merged through pull request 16; see the
[implementation record](02-implementation.md#review-of-pull-request-18).

## Merged, 2026-12-25

- [Pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19) into the feature branch: merge commit `9309be4`, on the owner's word.
  The validations of pull request 18 passed again there: [validation record](03-validation.md),
  section "After the merge of the correction".
- [Pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18) into `main`: merge commit `9c958b6`, by the owner, without a remark.
  CI on `main`: [run 51807071939](https://github.com/jeremienunez/tacosGPU/actions/runs/51807071939), six jobs passed.

The decisions listed for the owner stay as delivered. One came with the correction: the
second writing of the positions rounds the size of a head twice, which changes nothing
that its oracle writes or that a test reads.

## Next action

Scope the first slice of TG-005 on `feature/tg-005-model-configuration`: the
configuration of the pinned model read from its file. The block that puts the operators
of TG-004 together follows, then the tokenizer, the bounded cache of keys and values,
the session and the sampler.
