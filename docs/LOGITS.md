# Full logits for the two S12 sequences

[S12](GENERATION.md) checks the choices made during free generation.
[S13](../crates/tacosgpu-core/tests/model_logits.rs) replays the same IDs
in both implementations. At every position it compares all 151,669 scores
for the next token, including scores that would never win.

| Case | Input IDs | Added IDs | Rows after tokens | Decisions checked |
|---|---:|---:|---|---|
| `even-numbers` | 15 | 8 | 0–22 | 8 tokens at positions 14–21 |
| `chat-with-system` | 33 | 1 | 0–33 | `10331` at 32 and EOS `151645` at 33 |

Each case starts with empty history. The final row of the first case
is compared even though the quota prevents a ninth choice. The second
case ends with the decision to stop. The end marker adds no row.
The [input reader](../crates/tacosgpu-core/tests/support/logits/reference.rs)
checks the positions, token IDs, lengths, stop reasons and recorded choices.

## Independent calculation

Both implementations read the same [pinned GGUF](MODEL.md), checked for
size and SHA-256. The engine uses its GGUF reader, `ModelWeights::advance`,
a 34-slot KV cache and `write_scores`. The two test-only modules below
use only the Rust standard library.

- [Weights](../crates/tacosgpu-core/tests/support/logits/weights.rs) reads
  tensor ranges from the [gguf-py directory](../fixtures/bonsai-1.7b/reference_directory.tsv).
  It expands each entire Q1_0 row before applying it to every position.
  Binary16 scales are evaluated from the integer significand and exponent.
- [The oracle](../crates/tacosgpu-core/tests/support/logits/oracle.rs)
  evaluates the whole sequence layer by layer. Each query sees only its
  prefix. It computes the YaRN frequencies directly as powers of the base
  and uses standard library math. The engine advances one token at a time
  and constructs frequencies by repeated multiplication. Both follow the
  [scalar contract](FORMAT.md#interleaved-ggml-q1_0-payload) with F32
  products and activations, ordered F64 sums and F32 outputs.

The dimensions, 28 blocks, head grouping, RMS epsilon and YaRN parameters
are specific to this model. The test allocates one model file, per-layer
scratch, up to 34 oracle score rows (20,626,984 bytes) and one engine row.
The optional raw comparison below adds up to 20,626,984 bytes plus one
decoded row. This is a test harness memory budget. A01 needs device measurements.

## Measurements and limits

Linux x86-64, Rust 1.101.0, release build on 2026-12-27. Across 8,645,133
scores, both paths gave finite values and agreed on all 57 first choices,
including all ten S12 decisions. Positions and token IDs start at zero.

| Engine versus scalar oracle | Even numbers | Chat with system |
|---|---:|---:|
| Maximum absolute error | 2.861023e-6 | 5.722046e-6 |
| Position and vocabulary ID at that maximum | 10, 476 | 13, 53505 |
| Mean absolute error | 2.934613e-7 | 4.372640e-7 |
| Maximum relative error for reference magnitude ≥ 1 | 1.726325e-6 | 4.361209e-6 |
| Maximum relative error for any nonzero reference | 0.148756 | 0.203946 |
| Smallest lead over second place | 0.232947 | 0.090683 |

The [native Linux runs](../icm/runs/s2-logits/03-validation.md#native-linux-checks)
on x86-64 and ARM64 reproduced both absolute maxima, their positions
and all 57 first choices with Rust 1.100.1.

The [comparison](../crates/tacosgpu-core/tests/support/logits/comparison.rs)
uses the oracle score as the reference. These limits round up roughly
three times the observed maxima to allow for rounding variation.

- Require absolute error ≤ **2e-5** for every score.
- At reference magnitude ≥ 1, also require relative error ≤ **1.5e-5**.
  Divide the absolute error by the reference magnitude. Count zeros
  separately and omit them only from the ratio. At chat position 31,
  ID 51177, a reference near −7.24e-6 gives a ratio of 0.204 for an
  absolute error below 1.5e-6. This is why small scores use the absolute bound.
- A lead ≤ **4e-5** is a near tie because both leading scores could move
  by the full absolute allowance in opposite directions. Require the same
  winner outside this band and for every S12 decision. Every score still
  has to pass. The narrowest lead occurred at chat position 24, where
  ID 378 beat 198. No row was a near tie.
- [S14](../features/generation.feature) checks non-finite values on both
  sides, length errors, zeros, close choices and errors in losing scores.

The [frozen rows](../fixtures/bonsai-1.7b/scalar_logits.tsv) independently
anchor the oracle's top two IDs, their scores and three probes per position.
The live engine comparison always covers the entire vocabulary.
The limits apply to these two workloads only.

## Distance from llama.cpp

The [pinned runtime](REFERENCE.md) rounds activations to Q8 before Q1_0
products. Its own cross-platform limits serve a separate comparison.
The following measurements use the x86-64 runtime at `868803e`.
The rebuilt file matched all 186 data lines and both full-row digests.
All 57 winners agreed. The smallest llama.cpp lead was 0.051587.

| Difference from llama.cpp | Even numbers | Chat with system |
|---|---:|---:|
| Maximum absolute error on stored scores, engine | 0.064011 | 0.122748 |
| Maximum absolute error on all scores, engine | 0.125069 | 0.206035 |
| Mean absolute error on all scores, engine | 0.013012 | 0.019137 |
| Maximum absolute error on all scores, oracle | 0.125069 | 0.206037 |
| Position and ID at the full-row maximum | 3, 76125 | 28, 110768 |

The [record](../fixtures/bonsai-1.7b/reference_outputs.tsv) retains only
eight leaders and 16 regular samples per row. Both largest errors lie
outside that sample. The comparison reports differences without assuming
that quantization alone explains them.

## Reproduce

Run the offline checks from the workspace root. Set the GGUF path as in
the [quick start](../README.md#quick-start-rust-181). The second command
runs the full F32 comparison and measures the stored llama.cpp samples.

```sh
cargo test --locked --offline -p tacosgpu-core --test model_logits
cargo test --release --locked --offline -p tacosgpu-core --test model_logits -- --ignored --nocapture --test-threads=1
```

For the full llama.cpp comparison, follow the [reference build](REFERENCE.md#run-it)
on x86-64 with `--exact` and `--keep /path/outside/kept`. Export
`TACOSGPU_LLAMA_ROWS=/path/outside/kept` and rerun the release command.
It requires the exact byte counts and recorded SHA-256 digests of both
`out.logits` files. Unset the variable to return to the stored samples.

To inspect the compact fixture, export `TACOSGPU_PRINT_GOLDEN=1` before
the release command. On each line containing `golden` followed by a tab,
the remainder is one data row in fixture order. Keep the model, full
score rows and raw prompts outside Git.
