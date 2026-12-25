# BDD — state and acceptance strategy

The Gherkin files are in French for the PO. A stable @bdd_* tag identifies each scenario. @implemented means a matching Rust test exists, NOT that it has run. @planned is an explicit requirement, not a skipped passing test. @stretch marks quantitative ambitions.

We intentionally use dependency-free Rust integration tests with Given/When/Then assertions in the initial slice, not a full Cucumber runtime. scripts/check_bdd.py verifies the one-to-one binding between implemented tags and test functions. Every PR adding a feature must add or update the linked test, or mark the scenario planned and state why.

| Scenario | Expected | Status |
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
| M04 | synthetic Qwen3 directory without payload: shape, then weights 15,776, scales 1,556, tokenizer 107, logits 20, KV cache 786,432 in 32-bit and 393,216 in 16-bit at context 512 | Passed (x86-64 / ARM64 / WASM32) |
| M05 | Reject an unsupported architecture, missing or invalid keys, inconsistent shapes and K/V projections beyond the declared count, even after a gap. An index greater than `usize::MAX` gives `SizeOverflow`. | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51614105236) |
| M06 | ContextOutOfRange for 0 and 4,097 with trained 4,096; bounds accepted; SizeOverflow against exact 128-bit arithmetic | Passed (x86-64 / ARM64 / WASM32) |
| M07 | plan from the file plus stated working bytes: admitted at 808,891, refused at 808,890; context 2,048 refused with required 3,168,187 | Passed (x86-64 / ARM64 / WASM32) |
| M08 | File position and buffer length both equal the first tensor offset of 5,945,120 bytes. All 11 [reference lines](../fixtures/bonsai-1.7b/memory_plan.tsv) match, including 117,440,512 bytes of F32 KV cache at context 512. | [Passed on x86-64 and ARM64](https://github.com/jeremienunez/tacosGPU/actions/runs/51614105195) with the pinned file. Ignored by default. |
| G02 | hostile GGUF: every truncated prefix, excessive counts, lengths and dimensions, overflow, 712 directory bytes × 3 alterations | Passed (x86-64 / ARM64) |
| G03 | Q1_0 tensor by name: 72 bytes borrowed at offset 736, projection [-192, -96] | Passed (x86-64 / ARM64) |
| G04 | F32 and F16 ranges of 12 bytes at 832 and 864; TypeMismatch; alignment 32, 64 and default | Passed (x86-64 / ARM64) |
| G05 | 16 metadata pairs over the 13 value types, file order, absent key | Passed (x86-64 / ARM64) |
| G06 | caller limits exceeded by one; IndexTooSmall with the required size; key and name ceilings | Passed (x86-64 / ARM64) |
| G07 | invalid UTF-8, keys, names, rank, dimensions, Q1_0 block and alignment | Passed (x86-64 / ARM64) |
| G08 | InvalidOffset / DataOutOfBounds / UnsupportedTensorType; no coerced tensor | Passed (x86-64 / ARM64) |
| G09 | BadMagic / UnsupportedVersion / InvalidMetadataType / InvalidBool | Passed (x86-64 / ARM64) |
| G10 | directory-only prefix: data offset, required length and tensor total; absent payload refused | Passed (x86-64 / ARM64) |
| G01 | pinned Bonsai GGUF: 32 pairs and 310 tensors equal to the manifest of the reference reader; payloads are views into the file | Passed (x86-64 / ARM64) in its own workflow; ignored by a default test run |
| O01 | square root without the standard library: 38 words, the fingerprint of 261,152 swept values, and the processor's own root on 1,049,091 floats; NaN for a negative value | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) |
| O02 | exponential without the standard library: 59 words and the fingerprints of 272,875 swept values; exactly 1 at zero; infinity or zero past both ends | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) |
| O03 | RMS normalization: 15 cases word for word, with rows of 2048 values and 16 rows of 128; squares, then their mean, rounded to 32 bits; a product under the smallest normal float loses its digits: 0 for the smallest value, the largest gain and an epsilon of 4, 16,777,215 steps from the exact result | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) |
| O04 | gated activation: 6 cases word for word, one of 6144 values; zero for a gate at -88.73 or under; a quotient under the smallest normal float loses its digits: 0 for the smallest gate and the largest value, 16,777,215 steps from the exact result | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) |
| O05 | softmax: 10 cases word for word, up to 4096 scores; each probability between 0 and 1; each row adds up to 1 within 2^-22 | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) |
| O06 | residual addition: 6 cases word for word | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) |
| O07 | InvalidLength / InvalidEpsilon / InvalidScale / NonFiniteInput, looked for in that order, values left as they were, a valid first row included when the NaN is in the second; NonFiniteOutput for a result outside the 32-bit range | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) |
| P01 | logarithm without the standard library: 47 words and the fingerprint of 130,584 swept values; exactly zero for 1; minus infinity for zero, NaN for a negative value | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P02 | sine and cosine without the standard library: 77 words each and the fingerprints of 116,558 swept values each, every one between -1 and 1; the eight 32-bit floats closest to a whole number of quarter turns are among the angles; the same zero for the sine of a zero and exactly 1 for its cosine; NaN for an infinity | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P03 | table of one position: 38 tables word for word, over 16 plans; the magnitude and a positive zero at position 0; a position rounded to a 32-bit float first; a row of another length refused, untouched; a step between pairs of exactly 1, where every pair has the angle of the position | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P04 | pinned model with its YaRN extension: 6 pairs at 2 positions word for word; magnitude 1.1386294; pairs 0 to 17 at full speed, pairs 34 to 63 four times slower, pairs 18 to 33 neither | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P05 | rotation of queries and keys: 16 cases word for word, with the 16 heads of queries and the 8 heads of keys of the pinned model; a table of 1, 0 turns nothing, a table of 0, 1 makes a quarter turn | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P06 | embedding lookup: 4 cases word for word, one of 2048 values per row; each row is the one that the 1-bit table decodes, a repeated token included | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| P07 | plans refused in the order InvalidShape / InvalidFrequency / InvalidScale / InvalidShape, the three largest factors included; rotations in the order InvalidLength / InvalidScale / NonFiniteInput, nothing written, the bad value after valid ones; NonFiniteOutput for a result outside the 32-bit range, the first one of a pair alone and the second one alone, in the second row too; lookups for InvalidLength then RowOutOfRange, nothing written | [Passed on x86-64, ARM64 and WASM32](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) |
| A01/A02 | ARM inference + throughput/energy comparison | Planned |
| W01–W05 | WASM fallback, WebGPU limits, BitGPU comparison, offline, cancellation | Planned |
| T01/T02 | sustained mobile + Eco profile | Planned |
| H01/K01/S01 | hybrid model, paged Q8, session isolation | Planned |

## Test layers

1. Independent reference: fixtures + Python mathematical oracle. Does not execute Rust or validate its compilation.
2. Rust integration: exact results, malformed data, arithmetic overflow, mixed signs, nonfinite results, repeated scratch.
3. Real-model differential: pin GGUF, tokenizer, reference runtime commit, tokens and logits; compare context lengths and numerical gates in PO. The pins and the [reference tokens and logits](REFERENCE.md) exist; no Rust test is compared with them yet.
4. Target devices: real ARM Linux, older Android, OnePlus 15, browser without GPU, mobile GPUs, iOS as available. Record failures, not just successes.
5. Performance: report median, dispersion, peak memory, energy only with measurement, 30 min stability. Compare exact weights, same context, dtype, device and output quality. Do not derive LLM throughput from synthetic kernels.

## Test evidence

[CI run 51383659847](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847) passed at commit `5c45f09`: 17 mapped Rust BDD tests, registry and independent oracle, release builds and binary/ternary benchmark smoke tests on Linux x86-64 and ARM64. WASM32 compilation passed, not browser execution. Format/lint, real-model inference and device performance have no passing evidence yet.

G02 to G10 were added afterwards with the [GGUF reader](GGUF.md). [CI run 51437360015](https://github.com/jeremienunez/tacosGPU/actions/runs/51437360015) passed at commit `efc96b4`: the 26 mapped tests, the registry, the oracle, release builds and benchmark smoke tests on Linux x86-64 and native ARM64, and WASM32 compilation. Local runs with the minimum Rust version, Clippy and deliberate alterations of the reader are in the [validation record](../icm/runs/s1-gguf-parser/03-validation.md). After the owner's review, [CI run 51441475451](https://github.com/jeremienunez/tacosGPU/actions/runs/51441475451) passed at commit `438b286` on the same runners, and its new `wasm-test` job passed the same 26 tests as `wasm32-wasip1` under Node.js. That run covers a 32-bit `usize`, not a browser: W01 to W05 stay planned. All GGUF fixtures are synthetic. Thirteen planned scenarios remain unexecuted, G01 included. Subsequent changes require their own checks. See [agent changelog](../CHANGELOG.md) and [active work](../icm/active.md).

G01 was implemented afterwards on the [pinned Bonsai file](MODEL.md), which leaves twelve planned scenarios. The test needs the 248 MB file: a default `cargo test` reports it as ignored, and asked to run without the file it fails. The [Real model import](../.github/workflows/model.yml) workflow fetches the pinned files, has the reference reader reproduce the committed manifest, then runs the test. [Run 51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674) passed at commit `c5e5e0e` on Linux x86-64 and native ARM64, as [run 51462764724](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764724) had at `13b67c0`. G01 covers the directory, the payload checksums, the scales and the first row of each Q1_0 tensor: it is not evidence of a tokenizer, of inference or of any device, and it does not run as WASM32. See the [validation record](../icm/runs/s0-pinned-model/03-validation.md).

The [reference run](REFERENCE.md) came next and closes no scenario. It records what llama.cpp, at the pinned revision, computes on the pinned file for 20 fixed prompts: token ids, 8 greedy continuations and the logits after each token. In [run 51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636) the x86-64 runner reproduced the recorded file line for line and the native ARM64 runner gave the same token ids with logits within the written tolerance. No Rust test reads that file yet: the tokenizer and generation scenarios will.

The [memory accounting](MEMORY.md) added M04 to M08. M04 to M07 count the bytes that a small synthetic model file fixes and check every refusal; they run in the default test run, also as WASM32, where a 32-bit `usize` makes the overflow cases real. M08 counts the same items on the pinned file from its directory alone and must find the lines that a Python script computes from the reference manifest. Runs [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589) and [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483) passed at commit `76ab6c7` on Linux x86-64 and native ARM64. These scenarios are arithmetic on a directory: they are not evidence of measured memory, of inference or of any device. See the [validation record](../icm/runs/s0-memory-accounting/03-validation.md).

The [row operators](OPERATORS.md) added O01 to O07, the first scenarios of TG-004. Their expected results are 32-bit words written by a Python oracle that shares no code with the crate and compares each word with exact arithmetic before writing it. [Run 51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) passed at commit `d8043f6` on Linux x86-64, on native ARM64, as `wasm32-wasip1` under Node.js and with Rust 1.81: the same file of words is found on the three architectures, and the oracle writes it again on both Linux runners. These scenarios check operators on rows of values. They read no model file and are not evidence of inference, of agreement with the reference runtime on a real model, of speed or of any device. After the owner's review of pull request 14, O03 and O04 also assert the digits lost when an intermediate value falls under the smallest normal float, and O07 a NaN in a later row: [run 51654041178](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) passed at commit `f0b811b` on the same four configurations, after [run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655) had failed on the tests alone. See the [validation record](../icm/runs/s2-row-operators/03-validation.md).

The [embedding lookup and the rotary positions](POSITIONS.md) added P01 to P07, the second slice of TG-004. Their expected results are 32-bit words written by a second Python oracle that shares no code with the crate and requires each compared word to be the one that exact arithmetic fixes before writing it. [Run 51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) passed at commit `4b04464` on Linux x86-64, on native ARM64, as `wasm32-wasip1` under Node.js and with Rust 1.81: the same file of words is found on the three architectures, and the oracle writes it again on both Linux runners. These scenarios check functions on rows of values and on small 1-bit tables. They read no model file and are not evidence of inference, of agreement with the reference runtime on a real model, of speed or of any device. See the [validation record](../icm/runs/s2-embedding-rope/03-validation.md).
