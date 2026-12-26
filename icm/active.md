# Active work item

run_id: s2-tokenizer

- Task: TG-005 / S2 — model and session, fourth slice: the tokenizer of the pinned file, from a
  text to its tokens and from a token to its bytes.
- Scope: [01-scope.md](runs/s2-tokenizer/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s2-tokenizer/01-scope.check.md).
- Implementation: [02-implementation.md](runs/s2-tokenizer/02-implementation.md), gate
  [02-implementation.check.md](runs/s2-tokenizer/02-implementation.check.md).
- Validation: [03-validation.md](runs/s2-tokenizer/03-validation.md), gate
  [03-validation.check.md](runs/s2-tokenizer/03-validation.check.md).
- Delivery: [04-delivery.md](runs/s2-tokenizer/04-delivery.md), gate
  [04-delivery.check.md](runs/s2-tokenizer/04-delivery.check.md).
- Branch `feature/tg-005-tokenizer`, cut from `main` at `c08c1ad`, merged into `main` as
  `fbc3634` through [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26).
- Previous item: TG-005 third slice, run [s2-block](runs/s2-block/04-delivery.md),
  merged into `main` as `c08c1ad` through [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24),
  with its correction [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25).
- Before it: TG-005 second slice, run [s2-model-weights](runs/s2-model-weights/04-delivery.md),
  merged into `main` as `3a43ec7` through [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22),
  with its correction [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23).
- Before it: TG-005 first slice, run [s2-model-configuration](runs/s2-model-configuration/04-delivery.md),
  merged into `main` as `0ca192e` through [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20),
  with its correction [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21).
- Before it: TG-004 third slice, run [s2-attention](runs/s2-attention/04-delivery.md),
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
