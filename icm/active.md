# Active work item

run_id: s0-pinned-model

- Task: TG-002 / S0 — pinned real model and its directory (G01).
- Scope: [01-scope.md](runs/s0-pinned-model/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-pinned-model/01-scope.check.md).
- Implementation: [02-implementation.md](runs/s0-pinned-model/02-implementation.md),
  [gate](runs/s0-pinned-model/02-implementation.check.md).
- Validation: [03-validation.md](runs/s0-pinned-model/03-validation.md). Its
  [gate](runs/s0-pinned-model/03-validation.check.md) is failed on purpose until G01
  has run in CI on x86-64 and native ARM64: the branch must be published first.
- Previous item: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
