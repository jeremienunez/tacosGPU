# Active work item

run_id: s0-toolchain-hygiene

- Task: TG-003 / S0 — toolchain hygiene, first slice: formatting, Clippy and the minimum Rust version checked in CI; the kernel file under 200 lines.
- Scope: [01-scope.md](runs/s0-toolchain-hygiene/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s0-toolchain-hygiene/01-scope.check.md).
- [Implementation](runs/s0-toolchain-hygiene/02-implementation.md), [validation](runs/s0-toolchain-hygiene/03-validation.md) and [delivery](runs/s0-toolchain-hygiene/04-delivery.md).
- Branch `feature/tg-003-toolchain-hygiene`, cut from `main` at `51a2846`, proposed as [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12).
  Not merged: merging is the owner's decision.
- Previous item: TG-002, run [s0-memory-accounting](runs/s0-memory-accounting/04-delivery.md),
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
