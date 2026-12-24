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

## Next action

The owner reviews pull request 16. After its merge, scope the third slice of TG-004 on
`feature/tg-004-attention`: grouped-query attention, with the operators and the
positions of the two first slices.
