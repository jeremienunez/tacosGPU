# BDD — state and acceptance strategy

The Gherkin files are in French for the PO. A stable @bdd_* tag identifies each scenario. @implemented means a matching Rust test exists, NOT that it has run. @planned is an explicit requirement, not a skipped passing test. @stretch marks quantitative ambitions.

We intentionally use dependency-free Rust integration tests with Given/When/Then assertions in the initial slice, not a full Cucumber runtime. scripts/check_bdd.py verifies the one-to-one binding between implemented tags and test functions. Every PR adding a feature must add or update the linked test, or mark the scenario planned and state why.

| Scenario | Expected | Status at baseline 5c45f09 |
|---|---|---|
| Q01 | [-3.75, 15] | Passed (x86-64 / ARM64) |
| Q02 | [-1] | Passed (x86-64 / ARM64) |
| Q03 | [-255] binary, [-127] ternary | Passed (x86-64 / ARM64) |
| Q04 | InvalidCode | Passed (x86-64 / ARM64) |
| Q05 | InvalidShape / InvalidLength / InvalidPadding / InvalidScale | Passed (x86-64 / ARM64) |
| Q06 | SizeOverflow before allocation | Passed (x86-64 / ARM64) |
| Q07 | InvalidLength; sentinel unchanged | Passed (x86-64 / ARM64) |
| Q08 | NonFiniteInput / NonFiniteOutput / InvalidScale | Passed (x86-64 / ARM64) |
| Q09 | exact parity across 72 matrix configurations | Passed (x86-64 / ARM64) |
| Q10 | 3, 0, -128 on reused workspace | Passed (x86-64 / ARM64) |
| Q11 | Q1_0 signs at indices 0, 7, 8, 127 and projection -60 | Passed (x86-64 / ARM64) |
| Q12 | multi-block projection [-192, -96] | Passed (x86-64 / ARM64) |
| Q13 | reject invalid sizes, FP16 NaNs/infinities, out-of-range rows | Passed (x86-64 / ARM64) |
| Q14 | preserve signed zeros, subnormals and finite extreme scales | Passed (x86-64 / ARM64) |
| M01 | 800-byte plan admitted at exactly 800 | Passed (x86-64 / ARM64) |
| M02 | 500 bytes refused at budget 499 | Passed (x86-64 / ARM64) |
| M03 | SizeOverflow | Passed (x86-64 / ARM64) |
| G01/G02 | actual GGUF valid + malformed reject | Planned |
| A01/A02 | ARM inference + throughput/energy comparison | Planned |
| W01–W05 | WASM fallback, WebGPU limits, BitGPU comparison, offline, cancellation | Planned |
| T01/T02 | sustained mobile + Eco profile | Planned |
| H01/K01/S01 | hybrid model, paged Q8, session isolation | Planned |

## Test layers

1. Independent reference: fixtures + Python mathematical oracle. Does not execute Rust or validate its compilation.
2. Rust integration: exact results, malformed data, arithmetic overflow, mixed signs, nonfinite results, repeated scratch.
3. Real-model differential: pin GGUF, tokenizer, reference runtime commit, tokens and logits; compare context lengths and numerical gates in PO.
4. Target devices: real ARM Linux, older Android, OnePlus 15, browser without GPU, mobile GPUs, iOS as available. Record failures, not just successes.
5. Performance: report median, dispersion, peak memory, energy only with measurement, 30 min stability. Compare exact weights, same context, dtype, device and output quality. Do not derive LLM throughput from synthetic kernels.

## Test evidence

[CI run 51383659847](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847) passed at commit `5c45f09`: 17 mapped Rust BDD tests, registry and independent oracle, release builds and binary/ternary benchmark smoke tests on Linux x86-64 and ARM64. WASM32 compilation passed, not browser execution. Fourteen planned scenarios remain unexecuted. Format/lint, real-model inference and device performance have no passing evidence yet. Subsequent changes require their own checks. See [agent changelog](../CHANGELOG.md) and [active work](../icm/active.md).
