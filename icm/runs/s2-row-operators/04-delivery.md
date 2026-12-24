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

## Next action

After the merge, scope the second slice of TG-004 on a new `feature/tg-004-` branch: the
embedding lookup and the rotary positions, with a sine and a cosine that give the same
words on every machine.
