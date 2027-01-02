# What was checked, and how

[S08](SESSION.md#on-the-real-file) compares 154 recorded scores per token
for one 12-token input. The [cache size](MEMORY.md#figures-of-the-pinned-model) is calculated from the model dimensions.

| Check | What was verified |
| :--- | :--- |
| [Plain text · L03](../features/cli.feature) | 15 input tokens, eight generated IDs matching the reference, exact UTF-8 bytes and `Limit`. |
| [Chat · L04](../features/cli.feature) | A 33-token prompt yields `Blue` then `Eos` at context 34. The end token stays out of the answer. |
| [Boundaries · L01, L02, L05](../crates/tacosgpu-cli/tests/) | Invalid inputs, split characters, output failures, a full cache and a zero quota. |
| [Scores · S08](SESSION.md#on-the-real-file) | The top five IDs match BitGPU in order for each of 12 tokens. The largest observed absolute difference among the recorded logits is 0.0000287. |
| [Panel experiment · GB07](PANELS.md) | On one OnePlus CPU core, the seven first-block projection calls took a median 20.40 ms versus 80.39 ms at 512 visible IDs. See [native selection](NATIVE.md) for whole-response dispatch. |
| [Full logits · S13](LOGITS.md) | On Linux x86-64 and ARM64, all 57 first choices matched a separate scalar F32 calculation. The maximum absolute error across 8,645,133 scores was 5.72 × 10⁻⁶ on each runner. |
| [Tokenizer · D01–D11](TOKENIZER.md) | Token IDs checked against llama.cpp on 111 small-vocabulary texts and 122 real-model texts. The splitting tests cover 133,481 texts. |

The [BDD matrix](BDD.md) links scenarios to tests. The
[model workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370247)
checks the [S12 score limits](LOGITS.md#measurements-and-limits) on both Linux runners.
The [core workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370248)
also runs eligible tests under WASI with Node.js.
[Browser generation](WEBGPU_GENERATION.md) runs the full model
on supported hardware. The [GPU experiments](../research/prefill/README.md)
report their test conditions and limitations.

## Run the checks and microbenchmarks

From the checkout, run the workspace tests and Python 3 checks.

```sh
cargo test --workspace --locked --offline
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
```

The default run skips tests that need the real model. With the variable
from the quick start set, run the CLI tests one at a time.

```sh
cargo test --release --locked --offline -p tacosgpu-cli --test pinned -- --ignored --test-threads=1
```

Inspect the GGUF directory or measure the synthetic binary and ternary
matrix-vector kernels.

```sh
cargo run --release --locked --offline -p tacosgpu-core --example gguf_directory -- "$TACOSGPU_BONSAI_GGUF"
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 binary
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 ternary
```

The benchmark takes rows (up to 4,096), columns (8,192), iterations (1,000)
and format. It compares two int8 implementations on identical weights and
reports median kernel timings in JSON.

Run the [generation benchmark](BENCHMARK.md) with the verified GGUF
from the quick start. Each trial exports JSON and CSV with load, TTFT,
prefill, decode, peak RSS and available temperatures.

```sh
python3 scripts/benchmark_generation.py --cap-4gb --output artifacts/list
```

The [CPU profile](BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
reports seven projections and grouped attention at 32 and 512 visible tokens.

The [OnePlus rehearsal](../icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
reached the 128-ID limit on the list and EOS on the chat. The list
skipped 58 even though all 128 choices agreed with the F32 oracle.
A01 remains open on physical 4 GB ARM64 hardware.

## Labs

The [edge lab](../research/edge/README.md) studies packed projections on hosted ARM64,
x86-64 and desktop Chrome/WASM, plus simulations of cache precision.
[Paper](../research/edge/paper/) · [Results in French](../research/edge/RESULTS.fr.md) · [Sources](../research/edge/SOURCES.md)

The [hybrid mobile lab](../research/hybrid/README.md) ran the 4B and 9B
ternary files on a phone GPU. There TacosGPU handles the streaming import
and BitGPU computes the tokens. It is separate from
[what runs today](../README.md#what-runs-today), where TacosGPU computes the tokens itself.
