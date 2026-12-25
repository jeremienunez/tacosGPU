# TG-004 delivery — the operators that act on one row of values

Branch `feature/tg-004-row-operators`, cut from `main` at `6eb91b7`, proposed as
[pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `f9c66bf` | records of the merge of pull request 13 |
| `ade5f22` | scope of the slice |
| `19ace74` | the Python oracle, its test, the fixture and the two CI steps |
| `3289eca` | square root and exponential; O01 and O02 |
| `6df4441` | the four operators and `InvalidEpsilon`; O03 to O07 |
| `5594534` | eleven expected results that pin the rounding of `k` and the 32-bit squares |
| `2d46548` | one expected result that pins the rounding of the mean |
| `d8043f6` | implementation record |

The commit that adds this record carries the validation record and the status updates
below.

## Evidence

[Validation record](03-validation.md). Scenarios O01 to O07 pass on x86-64, on native
ARM64, as WASM32 under Node.js and with Rust 1.81, in runs [51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) and
[51648290234](https://github.com/jeremienunez/tacosGPU/actions/runs/51648290234) on `d8043f6`. The expected words come from a Python oracle that shares no
code with the crate, compares each word with exact arithmetic and writes the same
fixture on both Linux runners. Of 57 deliberate faults, 54 make a scenario fail and 3
change no result on any 32-bit float.

## Status updates

- [TODO](../../../TODO.md): TG-004 has its own section; the box of the first slice is
  ticked, the two next slices are listed.
- [BDD matrix](../../../docs/BDD.md): rows O01 to O07, passed on x86-64, ARM64 and WASM32,
  and a paragraph of evidence. 39 mapped tests, 12 planned, 51 in total.
- [Context map](../../../CONTEXT.md): one row for the operators.
- [Development notes](../../../docs/DEVELOPMENT.md): one decision, two commands, the next issue.
- [README](../../../README.md): the counts of scenarios, one row of status, the page in the list.
- [Changelog](../../../CHANGELOG.md): a new entry on top.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the
  pull request: the core's own square root and exponential; definitions taken from the
  scalar code of the reference runtime; operators in place; the new error
  `InvalidEpsilon`; distances stated and checked, not proved; TG-004 in three slices.
  One more came with the deliberate faults: the exponential keeps a last term and two
  constants for ln 2 that change no result, as margins of its error analysis. The
  simpler form would give the same words.
- Not covered: a model file, the reference runtime on real activations, speed, a
  browser, a device. See the limits of the [validation record](03-validation.md).

## Correction of pull request 14

The owner's review of `127f3fd` asked for three corrections before merging: two P2 and
one P3. They are on `correction/tg-004-row-operators/pr-14`, cut from the feature at
`127f3fd`, proposed as [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) into the feature branch. Not merged:
merging is the owner's decision.

| Commit | Content |
|---|---|
| `6ba2a6f` | regression tests and the two cases of the review; red in [run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655) |
| `3de6848` | the exact checks refuse the six faults of the review |
| `f0b811b` | distances stated and checked on the real limits of the intermediate values; fixture of 137 lines; operators page |
| `d8e4678` | records and status documents |
| `1aa7b65` | one more case in O07: a bad value late in the other row of the gated activation |
| `f5a86fe` | record of the deliberate faults on the order of the checks |
| `5daa974` | regression tests for the owner's review of pull request 15; red in runs [51657165522](https://github.com/jeremienunez/tacosGPU/actions/runs/51657165522) and [51657175074](https://github.com/jeremienunez/tacosGPU/actions/runs/51657175074) |
| `59fde40` | exp(0) is exactly 1; a gate at -88.73 or under gives a zero: the two corrections of that review, as written |
| `318f536` | two checks of the same kind: exact zero or infinity past the ends of the exponential, exact zero far under the largest score |

The commit after `1aa7b65` records that last case, and the commit after `318f536` the
second review: the owner reviewed pull request 15 at `f5a86fe` and found two wrong
results that the oracle still accepted. Six jobs passed on `318f536` in runs
[51657887884](https://github.com/jeremienunez/tacosGPU/actions/runs/51657887884) and [51657892859](https://github.com/jeremienunez/tacosGPU/actions/runs/51657892859).

Evidence: [validation record](03-validation.md), section "Review fixes". The six jobs of
"Core correctness" passed on `f0b811b` in runs [51653956752](https://github.com/jeremienunez/tacosGPU/actions/runs/51653956752) and [51654041178](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178).

One decision of this correction is left to the owner: the normalization and the gated
activation keep the order of the reference runtime's scalar code. The digits that an
intermediate value loses under the smallest normal float are therefore stated on the
[operators page](../../../docs/OPERATORS.md) and checked by the oracle, not recovered. Recovering them means
another order of operations, and other words than that code gives.

After the merge of the correction, the validations of pull request 14 run again on the
feature branch before any merge into `main`.

## Merged, 2026-12-24

- [Pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) into the feature branch: merge commit `b0b496e`, on the owner's word.
  The validations of pull request 14 passed again there: [validation record](03-validation.md),
  section "After the merge of the correction".
- [Pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14) into `main`: merge commit `f041b0b`, by the owner, without a remark.
  CI on `main`: [run 51662075689](https://github.com/jeremienunez/tacosGPU/actions/runs/51662075689), six jobs passed.

The decision listed for the owner stays as delivered: the normalization and the gated
activation keep the order of the reference runtime's scalar code, and the digits lost
under the smallest normal float are stated and checked, not recovered.

## Next action

Scope the second slice of TG-004 on `feature/tg-004-embedding-rope`: the embedding lookup
and the rotary positions, with a sine and a cosine that give the same words on every
machine.
