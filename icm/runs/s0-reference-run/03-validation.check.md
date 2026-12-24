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

Review fixes, 2026-12-24, commit `2755e55` of [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8): pass.
The owner's review of pull request 7 found three defects that this gate had
missed; each was reproduced before its fix, locally only. After the fixes,
"Core correctness" ([51560597383](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597383), [51560589665](https://github.com/jeremienunez/tacosGPU/actions/runs/51560589665)), "Real model import"
([51560597394](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597394)) and "Reference runtime" ([51560597442](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597442)) passed on x86-64 and
native ARM64, and the recorded outputs are reproduced as before. Details in
the [validation record](03-validation.md), section "Review fixes".

Second correction, 2026-12-24. All three regression programs failed locally
on `f47bb57` and passed at `789880d`. The [validation record](03-validation.md#second-correction)
links the eight passing jobs, including native ARM64, x86-64 and WASM checks.
