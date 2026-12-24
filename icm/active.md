# Active work item

run_id: s0-memory-accounting

- Task: TG-002 / S0 — memory accounting of the pinned model: the bytes that the file fixes.
- Scope: [01-scope.md](runs/s0-memory-accounting/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-memory-accounting/01-scope.check.md).
- Branch `feature/tg-002-memory-accounting`, cut from `main` at `e032301`,
  merged into `main` as `51a2846` through [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10).
- [Correction 11](https://github.com/jeremienunez/tacosGPU/pull/11) targets the feature from
  `correction/tg-002-memory-accounting/pr-10`; merged into the feature as
  `b097254`, and the checks of PR 10 ran again on it before the merge into `main`.
- Records: [implementation](runs/s0-memory-accounting/02-implementation.md),
  [validation](runs/s0-memory-accounting/03-validation.md), [delivery](runs/s0-memory-accounting/04-delivery.md).
- Previous item: TG-002, run [s0-reference-run](runs/s0-reference-run/04-delivery.md),
  merged into `main` as `e032301` through [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7),
  with its corrections [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) and [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9).
- Before it: TG-002, run [s0-pinned-model](runs/s0-pinned-model/04-delivery.md),
  merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5),
  with its correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- Before it: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
