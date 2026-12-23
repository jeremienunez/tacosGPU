# BDD — state and acceptance strategy

The Gherkin files are in French for the PO. A stable @bdd_* tag identifies each scenario. @implemented means a matching Rust test exists, NOT that it has run. @planned is an explicit requirement, not a skipped passing test. @stretch marks quantitative ambitions.

We intentionally use dependency-free Rust integration tests with Given/When/Then assertions in the initial slice, not a full Cucumber runtime. scripts/check_bdd.py verifies the one-to-one binding between implemented tags and test functions. Every PR adding a feature must add or update the linked test, or mark the scenario planned and state why.

| Scenario | Expected | Status at initial commit |
|---|---|---|
| Q01 | [-3.75, 15] | Rust test written |
| Q02 | [-1] | Rust test written |
| Q03 | [-255] binary, [-127] ternary | Rust test written |
| Q04 | InvalidCode | Rust test written |
| Q05 | InvalidShape / InvalidLength / InvalidPadding / InvalidScale | Rust test written |
| Q06 | SizeOverflow before allocation | Rust test written |
| Q07 | InvalidLength; sentinel unchanged | Rust test written |
| Q08 | NonFiniteInput / NonFiniteOutput / InvalidScale | Rust test written |
| Q09 | exact parity across 72 matrix configurations | Rust test written |
| Q10 | 3, 0, -128 on reused workspace | Rust test written |
| Q11 | Q1_0 signs at indices 0, 7, 8, 127 and projection -60 | Rust test written |
| Q12 | multi-block projection [-192, -96] | Rust test written |
| Q13 | reject invalid sizes, FP16 NaNs/infinities, out-of-range rows | Rust test written |
| Q14 | preserve signed zeros, subnormals and finite extreme scales | Rust test written |
| M01 | 800-byte plan admitted at exactly 800 | Rust test written |
| M02 | 500 bytes refused at budget 499 | Rust test written |
| M03 | SizeOverflow | Rust test written |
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

Initial local environment has no cargo/rustc. Registry checker and Python oracle are run separately and the Rust suite is pending until an equipped runner executes it. CI is configured; its presence is not evidence that it passed.
