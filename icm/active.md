# Active work item

run_id: s2-row-operators

- Task: TG-004 / S2 — reference inference, first slice: the operators that act on one row of values
  (RMS normalization, gated activation, softmax, residual addition) and their square root and exponential.
- Scope: [01-scope.md](runs/s2-row-operators/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s2-row-operators/01-scope.check.md).
- Records: [implementation](runs/s2-row-operators/02-implementation.md), [validation](runs/s2-row-operators/03-validation.md),
  [delivery](runs/s2-row-operators/04-delivery.md).
- Branch `feature/tg-004-row-operators`, cut from `main` at `6eb91b7`, proposed as
  [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14). Not merged: merging is the owner's decision.
- The owner's review of pull request 14 asked for three corrections. They are on
  `correction/tg-004-row-operators/pr-14`, cut from the feature at `127f3fd`, proposed as
  [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) into the feature branch. Not merged.
- Previous item: TG-003 second slice, run [s0-edge-study-layout](runs/s0-edge-study-layout/04-delivery.md),
  merged into `main` as `6eb91b7` through [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13).
- Before it: TG-003 first slice, run [s0-toolchain-hygiene](runs/s0-toolchain-hygiene/04-delivery.md),
  merged into `main` as `6207280` through [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12).
- Before it: TG-002, run [s0-memory-accounting](runs/s0-memory-accounting/04-delivery.md),
  merged into `main` as `51a2846` through [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10),
  with its correction [pull request 11](https://github.com/jeremienunez/tacosGPU/pull/11).
- Before it: TG-002, run [s0-reference-run](runs/s0-reference-run/04-delivery.md),
  merged into `main` as `e032301` through [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7),
  with its corrections [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) and [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9).
- Before it: TG-002, run [s0-pinned-model](runs/s0-pinned-model/04-delivery.md),
  merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5),
  with its correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- Before it: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
