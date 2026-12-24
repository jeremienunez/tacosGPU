# TG-002 delivery — memory accounting of the pinned model

## Correction for PR 10

[PR 11](https://github.com/jeremienunez/tacosGPU/pull/11) takes `correction/tg-002-memory-accounting/pr-10`
into `feature/tg-002-memory-accounting`, the head of [PR 10](https://github.com/jeremienunez/tacosGPU/pull/10).
The [implementation record](02-implementation.md#review-correction-for-pr-10) maps the three
fixes to the original commits. The [validation record](03-validation.md#correction-for-pr-10)
keeps the failing test run and the passing results for `d649376`.

## Original submission

Branch `feature/tg-002-memory-accounting`, cut from `main` at `e032301`,
proposed as [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `761b545` | records of the merge of pull requests 7 and 9 |
| `fa951a4` | scope of the slice |
| `9f67c09` | the memory folder of the crate: shape, bytes, refusals |
| `97b3400` | Python script, recorded figures and the script's test |
| `8fcc27e` | scenarios M04 to M08 and their tests, workflow steps |
| `3b7f7f6` | a comment of the script corrected |
| `ea1d384` | memory page and pointers to it |
| `76ab6c7` | implementation record |

The commit that adds this record carries the validation record, the CI
evidence and the status updates below.

## Evidence

[Validation record](03-validation.md): M04 to M07 passed on Linux x86-64,
native ARM64 and WASM32 in runs [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589) and [51609940726](https://github.com/jeremienunez/tacosGPU/actions/runs/51609940726). M08 passed on
the pinned file on x86-64 and native ARM64 in run [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483), after failing
without the file as required. The figures found are those the scope expected.

## Status updates

- [BDD matrix](../../../docs/BDD.md): M04 to M07 passed on x86-64, ARM64 and
  WASM32; M08 passed on x86-64 and ARM64 in its own workflow. 32 scenarios
  have a test, 12 stay planned.
- [TODO](../../../TODO.md): the box "Model memory accounting and target-device
  metadata" is split. The accounting is ticked; the device metadata stays
  open. A box is added for the owner's reading of NFR-03.
- [README](../../../README.md), [context map](../../../CONTEXT.md),
  [model page](../../../docs/MODEL.md), [development notes](../../../docs/DEVELOPMENT.md),
  [fixtures note](../../../fixtures/bonsai-1.7b/README.md) and [changelog](../../../CHANGELOG.md).

## Open items

- NFR-03: the KV cache at context 512 is 48.5 % of the tensor bytes in
  32-bit values and 24.2 % in 16-bit values, against a target of 25 % for the
  whole working overhead. Whether the cache counts is the owner's reading;
  the arithmetic is on the [memory page](../../../docs/MEMORY.md).
- Decisions left to the owner, listed in the [scope gate](01-scope.check.md)
  and in the pull request: only what the file fixes is counted; absent keys
  are refused; the tokenizer item is its stored bytes; the context is
  counted exactly.
- TG-002 keeps three open boxes: the project licence, the target-device
  metadata, and the device and browser baselines. The last two need the
  owner's devices.

## Merged, 2026-12-24

By the owner: [pull request 11](https://github.com/jeremienunez/tacosGPU/pull/11) into the feature branch as `b097254`, the validations of
pull request 10 run again on that commit and green, then [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10) into `main` as
`51a2846`. Runs: [validation record](03-validation.md#after-the-merge-of-the-correction-2026-12-24).
The sentences above that say "not merged" describe the state at the time they
were written.

## Next action

TG-003, on `feature/tg-003-toolchain-hygiene` cut from `main` at `51a2846`:
formatting and Clippy checked in CI, and the kernel file under 200 lines.
