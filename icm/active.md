# Active work item

run_id: s0-reference-run

- Task: TG-002 / S0 — run of the reference runtime: tokens and logits of the pinned model.
- Scope: [01-scope.md](runs/s0-reference-run/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-reference-run/01-scope.check.md).
- Records: [implementation](runs/s0-reference-run/02-implementation.md), [validation](runs/s0-reference-run/03-validation.md), [delivery](runs/s0-reference-run/04-delivery.md).
- Proposed as [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7), not merged.
- [Pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) merged into the feature branch at [`87111bf`](https://github.com/jeremienunez/tacosGPU/commit/87111bf13329b6b6ec7032705cbbee9bb51adc4d).
- [Pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) covers failed index checks and bounded prompt reads.
  Verify the [checks on pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7/checks) on the feature commit containing both corrections.
- Previous item: TG-002, run [s0-pinned-model](runs/s0-pinned-model/04-delivery.md),
  merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5),
  with its correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- Before it: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
