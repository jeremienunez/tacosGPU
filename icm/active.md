# Active work item

run_id: s0-reference-run

- Task: TG-002 / S0 — run of the reference runtime: tokens and logits of the pinned model.
- Scope: [01-scope.md](runs/s0-reference-run/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-reference-run/01-scope.check.md).
- Records: [implementation](runs/s0-reference-run/02-implementation.md), [validation](runs/s0-reference-run/03-validation.md), [delivery](runs/s0-reference-run/04-delivery.md).
- Proposed as [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7), not merged.
- Owner's review of pull request 7: three corrections, proposed as [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) into the feature branch, not merged.
- Previous item: TG-002, run [s0-pinned-model](runs/s0-pinned-model/04-delivery.md),
  merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5),
  with its correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- Before it: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
