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
