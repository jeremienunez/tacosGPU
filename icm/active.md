# Active work item

run_id: s2-model-configuration

- Task: TG-005 / S2 — model and session, first slice: the configuration of a dense Qwen3 model,
  read from the directory of its file and checked against every tensor that it must hold.
- Scope: [01-scope.md](runs/s2-model-configuration/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s2-model-configuration/01-scope.check.md).
- Records: [implementation](runs/s2-model-configuration/02-implementation.md), [validation](runs/s2-model-configuration/03-validation.md),
  [delivery](runs/s2-model-configuration/04-delivery.md).
- Branch `feature/tg-005-model-configuration`, cut from `main` at `9c958b6`, proposed as
  [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20). Not merged: merging is the owner's decision.
- Owner's review of pull request 20, 2026-12-25: one P2 and three P3 in the Python
  validation, corrected on `correction/tg-005-model-configuration/pr-20`, proposed as
  [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21) into the feature branch.
- Owner's review of #21, 2026-12-25: the script opened the manifest twice; corrected on
  the same branch, in the same pull request. Not merged at this commit: the owner gave
  his word for the merge. After it, the validations of pull request 20 run again.
- Previous item: TG-004 third slice, run [s2-attention](runs/s2-attention/04-delivery.md),
  merged into `main` as `9c958b6` through [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18),
  with its correction [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19).
- Before it: TG-004 second slice, run [s2-embedding-rope](runs/s2-embedding-rope/04-delivery.md),
  merged into `main` as `a8f4606` through [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16),
  with its correction [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17).
- Before it: TG-004 first slice, run [s2-row-operators](runs/s2-row-operators/04-delivery.md),
  merged into `main` as `f041b0b` through [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14),
  with its correction [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15).
- Before it: TG-003 second slice, run [s0-edge-study-layout](runs/s0-edge-study-layout/04-delivery.md),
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
