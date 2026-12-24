pass

First attempt recorded as passed, 2026-12-24, on commit `294ee93` of [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7).
Four earlier attempts inside the stage failed or were found too weak; the
[validation record](03-validation.md) lists them and what each changed.

- Required baseline: registry, oracle, ICM and layout checks, workspace
  tests, release build, WASM32 compilation and the WASM32 test run passed in
  "Core correctness" on x86-64 and native ARM64, runs [51483339353](https://github.com/jeremienunez/tacosGPU/actions/runs/51483339353)
  and [51483346499](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346499). The registry, oracle and layout checks and the workspace tests also
  passed locally. No Rust file changed.
- Scope acceptance, run [51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636): the source of the runtime is fetched and
  verified, and the build leaves it untouched; the recorded outputs are
  reproduced line for line on x86-64 and within the written tolerance on
  native ARM64; the reference program agrees with `llama-tokenize` on 20
  prompts and with `llama-debug`, bit for bit, on 5.
- The tolerance and the required lead come from measured figures: 0.148 at
  most on a logit and 0.0193 on a mean between the two architectures, for
  tolerances of 0.5 and 0.06 and a lead of 1.0.
- "Real model import" still passes: run [51483346603](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346603).

Not covered, and not claimed: long contexts, close choices, sampling, the
distance between an exact 32-bit product and these logits, speed, memory,
devices. Next: 04_delivery.
