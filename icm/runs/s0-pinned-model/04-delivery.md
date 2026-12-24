# TG-002 delivery — pinned model and G01

## Shipped for review

Branch `feature/tg-002-pinned-model`, cut from `main` at `b95dacd`, proposed
as [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `cf3328f` | scope of the slice |
| `4a36762` | scripts that fetch the pinned files and the reference reader |
| `6d754f3` | reference script and committed manifest |
| `d632898` | test `bdd_g01`, scenario G01 moved to `model.feature` |
| `2026d30` | workflow "Real model import" |
| `13b67c0` | model page and status documents, local evidence |
| `c5e5e0e` | workflow moved to `actions/setup-python@v7` |

The commit that adds this record carries the CI evidence and the status
updates below. The library and the benchmark are unchanged.

## Evidence

[Validation record](03-validation.md): G01 passed on the pinned file on Linux
x86-64 and native ARM64 in runs [51462764724](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764724) and [51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674),
after the reference reader reproduced the committed manifest on each runner.
The usual CI passed on the same commits.

## Status updates

- [BDD matrix](../../../docs/BDD.md): G01 passed on x86-64 and ARM64, run by
  its own workflow, ignored by a default test run. 27 scenarios have a test,
  12 stay planned.
- [TODO](../../../TODO.md): the tokenizer, template and reference-reader pins
  and the G01 box are ticked. A box for a run of the reference runtime is added.
- [README](../../../README.md), [context map](../../../CONTEXT.md),
  [reader contract](../../../docs/GGUF.md), [development notes](../../../docs/DEVELOPMENT.md)
  and [changelog](../../../CHANGELOG.md).

## Correction of pull request 5

The owner's [review](https://github.com/jeremienunez/tacosGPU/pull/5#issuecomment-8013363525) asked for four changes before merging. They are
on `correction/tg-002-pinned-model/pr-5`, proposed as [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6)
into the feature branch. Not merged: that is the owner's decision.

| Commit | Content |
|---|---|
| `2042d98` | regression tests, failing on the scripts of `a580162` |
| `0c72ba9` | the tests run in CI on both Linux runners |
| `093eaba` | a download replaces its target only once verified |
| `3ce11d6` | the reference reader is reused only when unmodified |
| `7e62d76` | file hashed in pieces, tensors read as views |
| `c09beac` | Python 3.11 as the minimum |
| `cd562c7` | the workflow checks reuse after the real download and install |
| `573ef40` | model page |
| `fdb9e3a` | records of the first round |
| `daaa0e4` | regression tests for a directory in the place of a file, failing on `fdb9e3a` |
| `24ac718` | a directory, or a link to one, is refused before any download; `mv -fT --` |
| `7b34c42` | model page |

Evidence: [validation record](03-validation.md), section "Review fixes".
After the merge of pull request 6, the validations of pull request 5 run
again on the feature branch before any merge into `main`.

## Merged, 2026-12-24

At the owner's request: [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) into the feature branch as `5066c04`,
the validations of pull request 5 run again on that commit and green, then
[pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5) into `main` as `eb73e04`. Runs: [validation record](03-validation.md),
section "After the merge of the correction". The sentences above that say
"not merged" describe the state at the time they were written.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md)
  and in the pull request: a reader as reference, the meaning of "tokenizer
  with a known hash", a test ignored by default with its own workflow.
- Project licence: the owner's choice. The weights are published under the
  tag `apache-2.0`; nothing here is a legal review.
- TG-002 keeps three open boxes: licence, a run of the reference runtime with
  golden tokens and logits, and device and browser baselines.
- A correction asked in review goes through a branch
  `correction/tg-002-pinned-model/pr-5`, as [CONTRIBUTING](../../../CONTRIBUTING.md) requires.

## Next action

After the owner's review and merge of pull request 5: build llama.cpp at
`868803eb50d0c014f8c68a6ab94a877e90920416`, run it on the pinned files with
fixed prompts, and record the tokens and logits as the golden reference of
TG-002, on a new branch cut from `main`.
