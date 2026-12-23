# Active work item

run_id: s0-pinned-model

- Task: TG-002 / S0 — pinned real model and its directory (G01).
- Scope: [01-scope.md](runs/s0-pinned-model/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-pinned-model/01-scope.check.md).
- Implementation: [02-implementation.md](runs/s0-pinned-model/02-implementation.md),
  [gate](runs/s0-pinned-model/02-implementation.check.md).
- Validation: [03-validation.md](runs/s0-pinned-model/03-validation.md),
  [gate](runs/s0-pinned-model/03-validation.check.md): passed at the second attempt,
  once G01 had run in CI on x86-64 and native ARM64.
- Delivery: [04-delivery.md](runs/s0-pinned-model/04-delivery.md),
  [gate](runs/s0-pinned-model/04-delivery.check.md). Proposed as
  [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5). The owner's review asked for four changes:
  they are proposed as correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) into the feature branch.
  Next: the owner merges the correction, the validations of pull request 5 run again.
- Previous item: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
