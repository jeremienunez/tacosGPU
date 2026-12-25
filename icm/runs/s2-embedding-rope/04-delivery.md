# TG-004 delivery — the embedding lookup and the rotary positions

Branch `feature/tg-004-embedding-rope`, cut from `main` at `f041b0b`, proposed as
[pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `0ca1e56` | records of the merge of pull requests 15 and 14 |
| `c2e7639` | scope of the slice |
| `1542cc1` | the Python oracle, its test, the fixture of 268 lines and the two CI steps |
| `eb95691` | logarithm, sine and cosine; the plan and the table of the rotary positions; the rotation and the embedding lookup; `InvalidFrequency`; P01 to P07 |
| `ffc6909` | the positions page and the status documents |
| `4b04464` | implementation record and local validation |

The commit that adds this record carries the CI section of the validation record, its
gate and the status updates below.

## Evidence

[Validation record](03-validation.md). Scenarios P01 to P07 pass on x86-64, on native
ARM64, as WASM32 under Node.js and with Rust 1.81, in runs [51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) and
[51680842878](https://github.com/jeremienunez/tacosGPU/actions/runs/51680842878) on `4b04464`. The expected words come from a Python oracle that shares no
code with the crate, requires each compared word to be the one that exact arithmetic
fixes, and writes the same fixture on both Linux runners. Of 103 deliberate faults in
the Rust code and the fixture, 93 make a scenario fail and 10 change no result. Of 71
faults in the second writing, the oracle stops 67 and 4 change no line.

## Status updates

- [TODO](../../../TODO.md): the box of the second slice is ticked, with its evidence; the
  third slice is the next one.
- [BDD matrix](../../../docs/BDD.md): rows P01 to P07, passed on x86-64, ARM64 and WASM32,
  and a paragraph of evidence. 46 mapped tests, 12 planned, 58 in total.
- [Context map](../../../CONTEXT.md): one row for the positions.
- [Development notes](../../../docs/DEVELOPMENT.md): one decision, two commands, the next issue.
- [README](../../../README.md): the counts of scenarios, one row of status, the page in the list.
- [Changelog](../../../CHANGELOG.md): a new entry on top.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the
  pull request: the extended positions (YaRN) of the pinned model; the core's own
  logarithm, sine and cosine; definitions taken from the scalar code of the reference
  runtime; quarter turns taken away exactly for every float; a table per position,
  owned by the caller; the new error `InvalidFrequency`; a relative distance for the
  angle. Four more came with the work:
  - the three largest factors are refused with `InvalidScale`;
  - margins that change no result on any 32-bit float are kept: the last four terms of
    the logarithm's sum, the last two of the sine's and of the cosine's, the fourth
    word of 2/π. The simpler forms would give the same words;
  - the logarithm keeps its order of additions, which does not give the nearest float
    on three values of the fixture. Another order gives it there; none is proved to
    give it everywhere;
  - the oracle requires the nearest float on the values that it compares, which is more
    than the page states for every float. A value added later whose result is the
    other float stops the oracle until it is listed.
- Not covered: a model file, the reference runtime on real activations, speed, a
  browser, a device. See the limits of the [validation record](03-validation.md).

## Correction of pull request 16

The owner's review of `ca12db9` asked for two corrections before merging, both P3. They
are on `correction/tg-004-embedding-rope/pr-16`, cut from the feature at `ca12db9`,
proposed as [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17) into the feature branch. Not merged:
merging is the owner's decision.

| Commit | Content |
|---|---|
| `0754e44` | regression tests for the two points of the review; red in [run 51766377252](https://github.com/jeremienunez/tacosGPU/actions/runs/51766377252) |
| `3db4b8c` | the exact check of the plan accepts a step of exactly 1: the correction of the review, as written |
| `1638cf4` | of the same kind: a second result out of range in the last pair of the second row |
| `ed95faa` | of the same kind: the plan whose step is exactly 1, in P03 and in the test of the second writing |
| `3ffe10b` | the positions page: the accepted step of 1, and one limit more |
| `e11d5b7` | of the same kind: three parts of the exact checks that had no test |

The commit after `e11d5b7` carries these records.

Evidence: [validation record](03-validation.md), section "Review of pull request 16". The six
jobs of "Core correctness" passed on `e11d5b7` in runs [51771092396](https://github.com/jeremienunez/tacosGPU/actions/runs/51771092396) and [51771101152](https://github.com/jeremienunez/tacosGPU/actions/runs/51771101152).

One decision of this correction is left to the owner. With an extension and a base
within 64 words of 1, the oracle still refuses the plan of the second writing: a pair
where the speed changes, counted in millions, is not the whole number of exact
arithmetic. The plan of the review is therefore accepted without an extension and
refused with one. No table depends on the pair that differs, and no plan of the
fixture is concerned. Two ways are open: the check requires of such a pair the word
that the same operations give on fractions, as it does for the angles; or it says that
it cannot judge such a plan. Neither is done here.

After the merge of the correction, the validations of pull request 16 run again on the
feature branch before any merge into `main`.

## Merged, 2026-12-25

- [Pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17) into the feature branch: merge commit `d46cc55`, on the owner's word.
  The validations of pull request 16 passed again there: [validation record](03-validation.md),
  section "After the merge of the correction".
- [Pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16) into `main`: merge commit `a8f4606`, by the owner, without a remark.
  CI on `main`: [run 51775021335](https://github.com/jeremienunez/tacosGPU/actions/runs/51775021335), six jobs passed.

The decision listed for the owner stays as delivered: what the oracle should require of
the pairs where the speed changes, for a base next to 1 with an extension.

## Next action

Scope the third slice of TG-004 on `feature/tg-004-attention`: grouped-query attention,
with expected words from an independent oracle as for the two slices before it.
