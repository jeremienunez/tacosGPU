# TG-002 delivery — run of the reference runtime

## Shipped for review

Branch `feature/tg-002-reference-run`, cut from `main` at `eb73e04`, proposed
as [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `6eecb0a` | records of the merge of pull requests 5 and 6, left stale on `main` |
| `907c24a` | scope of the slice |
| `0f50bf1` | script that fetches the source of the runtime, with its test |
| `4eeb200` | `reference/`: build file and program; C++ and CMake counted by the layout check |
| `9889747` | prompts, driver and comparison, stand-in and test |
| `37b7c47` | comparison with the two upstream programs |
| `742330a`, `493a8a7` | the tests in the usual CI; workflow "Reference runtime" |
| `be5fe1f` | tolerance and prompts sized on the first measurement between architectures |
| `279d003` | recorded outputs; the workflow compares every run with them |
| `89fd33b` | own tolerance for the mean and the deviation of a row, test first |
| `294ee93` | job names of the workflow |

The commit that adds this record carries the reference page, the status
updates below and the stage records. The library and the benchmark are
unchanged.

## Evidence

[Validation record](03-validation.md). On `294ee93`, run [51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636): the x86-64
runner reproduces the recorded file line for line; the native ARM64 runner
gives the same token ids, with logits 0.134 away at most; both agree with
the two upstream programs. The usual CI and "Real model import" passed on
the same commit.

## Status updates

- [Reference page](../../../docs/REFERENCE.md): new. Runtime, settings, prompts, what is
  recorded, how to run and compare, measurements, limits.
- [README](../../../README.md), [context map](../../../CONTEXT.md), [model page](../../../docs/MODEL.md), [development notes](../../../docs/DEVELOPMENT.md)
  and [BDD matrix](../../../docs/BDD.md): the reference tokens and logits exist; nothing in the
  engine is compared with them yet. No scenario changes status.
- [TODO](../../../TODO.md): the boxes "build and run the reference runtime" and "prompts,
  reference tokens and logits" are ticked as proposed, not merged. Memory
  accounting and device metadata stay open in their own box. A note under
  TG-006 asks to measure the distance to an exact 32-bit product first.
- [Changelog](../../../CHANGELOG.md): new entry on top.

## Decisions left to the owner

- A C++ program, 179 lines, lives in the repository beside the Rust engine
  and is never linked to it.
- The reference is the 32-bit path of llama.cpp, not its default settings.
- The repository keeps summaries of the logits and a SHA-256, not the full
  rows, which weigh 90 MB.
- CI compiles llama.cpp at each run of the workflow, without a cache.
- Tolerance 0.5 on a logit, 0.06 on the mean and deviation of a row, lead of
  1.0 for a recorded choice.
- Continuations are short and stop before a close choice.

## Correction of pull request 7

The owner's review of `75c7984` asked for three corrections before merging:
one P1 and two P2. [Pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) merged
`correction/tg-002-reference-run/pr-7` into the feature branch at [`87111bf`](https://github.com/jeremienunez/tacosGPU/commit/87111bf13329b6b6ec7032705cbbee9bb51adc4d).

| Commit | Content |
|---|---|
| `a40b123` | regression tests, failing on the scripts of `75c7984` |
| `95cc2b9` | non-finite logits refused before anything is recorded |
| `07871fc` | a runtime source with files that Git was told not to compare is refused |
| `1b803e3` | the same refusal in the fetch of the reference reader |
| `f4b939b` | a kept directory that is not the run of the current prompts is refused |
| `2755e55` | comment of the reference program |

The commit that adds this section carries the documents and the records.

Evidence: [validation record](03-validation.md), section "Review fixes".
The three workflows passed again on `87111bf`.

## Second correction of pull request 7

[Pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) targets `feature/tg-002-reference-run` from
`correction/tg-002-reference-run/pr-7-02`. The [validation record](03-validation.md#second-correction)
links the tests in `f47bb57`, the source checks in `7cffd9b` and the
bounded prompt comparison in `789880d`.

## Merged, 2026-12-24

The owner merged [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) into the feature branch as `032a7b8`, then
[pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) into `main` as `e032301`. The three workflows passed on
`032a7b8` and on `main`: [validation record](03-validation.md), section "After the
merge of the corrections". The sentences above that say "proposed" or "not
merged" describe the state before these merges.

## Not shipped

Memory accounting, device metadata, device and browser baselines and the
project licence: other boxes of TG-002. Tokenizer and generation in the
engine: TG-005 and TG-006.

## Next action

Done: the jobs of pull request 7 passed on the feature commit that holds both
corrections, and the owner merged it.

Now: the memory accounting
of the pinned model, on a new branch `feature/tg-002-memory-accounting` cut
from `main`. From the directory of the pinned file, the bytes of each
component and of a KV cache at a given context length, with the existing
ledger.
