<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/hero-mobile.png">
    <img src="docs/assets/readme/hero.png" alt="TacosGPU · Local inference. Within your means. Each Q1_0 block stores 128 weights in 18 bytes, with 16 bytes of signs and a 2-byte scale." width="100%">
  </picture>
</p>

<p align="center">
  <a href="#roadmap">
    <picture>
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress-mobile.svg">
      <img src="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress.svg" alt="Weighted progress and estimated time to the S6 web MVP. View the roadmap." width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="#quick-start-rust-181">Quick start</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#memory">Memory</a> ·
  <a href="#validation">Validation</a> ·
  <a href="docs/DEVICES.md">Devices</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#contributing">Contributing</a> ·
  <a href="#license">MIT License</a>
</p>

# TacosGPU

**Run Bonsai 1.7B locally from the command line or in a browser.**
TacosGPU is a Rust inference engine for devices with limited memory.
The [CPU CLI](docs/CLI.md) accepts plain text or one chat turn. The
[offline HTML page](docs/WEB.md#open-a-single-html-file) requests
WebGPU and falls back to WebAssembly on supported browsers.

**Experimental.** The CLI and browser worker use the same
[pinned Q1_0 model](docs/MODEL.md). Sustained mobile performance and
the web release gates remain [open](#roadmap).
See [tested devices](docs/DEVICES.md) for what runs today.
The [4B, 9B and 27B study](research/scaling/README.md) used external
inference engines on desktop. Those models are outside the current CLI
and browser worker.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/evidence-mobile.png">
    <img src="docs/assets/readme/evidence.png" alt="Bonsai has 28 transformer blocks. S08 observed a maximum absolute difference of 0.0000287 on sampled logits versus BitGPU. The F32 cache at 512 tokens takes 112 MiB." width="100%">
  </picture>
</p>

[S08](docs/SESSION.md#on-the-real-file) compares 154 recorded scores per token
for one 12-token input. The [cache size](#memory) is calculated from the model dimensions.

## Quick start (Rust 1.81+)

On Linux, build the CLI and fetch the [pinned model](docs/MODEL.md) once.
The download script uses Bash, curl and GNU coreutils. It checks file sizes
and SHA-256 digests and keeps the model outside the checkout.

```sh
git clone https://github.com/jeremienunez/tacosGPU.git
cd tacosGPU
cargo build --release --locked --offline -p tacosgpu-cli
bash scripts/fetch_pinned_model.sh "$HOME/tacosgpu-models"
export TACOSGPU_BONSAI_GGUF="$HOME/tacosgpu-models/Bonsai-1.7B-Q1_0.gguf"
```

Try the first [reference prompt](features/cli.feature). Use `printf` to preserve the exact input.

```sh
printf '%s' '2, 4, 6, 8, 10,' | target/release/tacosgpu \
  --model "$TACOSGPU_BONSAI_GGUF" --context 34 --max-new-tokens 8
```

The continuation is ` 12, 14,` with a leading space and no final newline.
The CLI reports `stop Limit` on stderr. Redirect stdout to save just the answer.

For your own question, put UTF-8 text in `prompt.txt` and run one chat turn.

```sh
target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
  --chat --context 512 --max-new-tokens 128 < prompt.txt
```

On ARM64 with NEON and at least two available CPUs, [native generation](docs/NATIVE.md)
automatically uses four-row projections and up to four total threads.
Three helpers at most serve the entire response. Use `--threads 1` for the
scalar reference or `--threads 4` to request four threads explicitly.

The context holds the formatted prompt **and** the generated tokens.
The CLI accepts 1–2,048 tokens of capacity and rejects an oversized prompt
without truncating it. See the [CLI guide](docs/CLI.md) for system messages,
token tracing, exit codes and exact test commands.

### Try the browser build

Extract `TacosGPU.html` from the `TacosGPU-standalone` artifact in
[Core correctness](https://github.com/jeremienunez/tacosGPU/actions/workflows/ci.yml).
Open the file, select the local Bonsai GGUF and press **Générer**.
The page reports the active backend. It includes the license notices
and runs offline. The weights stay on your device.
See [build instructions](docs/WEB.md#build-the-offline-page).

## Architecture

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/architecture-mobile.png">
    <img src="docs/assets/readme/architecture.png" alt="The tokenizer turns text into IDs. The 28 transformer blocks and output projection produce 151,669 scores. The greedy sampler feeds each selected token back into the session until it stops." width="100%">
  </picture>
</p>

The [CLI](crates/tacosgpu-cli/) owns the model file, input and working buffers.
The dependency-free [Rust core](crates/tacosgpu-core/) runs with `no_std`.

1. The [loader](docs/WEIGHTS.md) reads the GGUF directory and borrows the
   compressed Q1_0 weights directly from the file buffer.
2. The [tokenizer](docs/TOKENIZER.md) encodes plain text or a [chat template](docs/TEXT.md).
   Marker strings inside a user message stay ordinary text.
3. The [session](docs/SESSION.md) advances each token through all 28 blocks
   and saves its keys and values in a fixed-capacity cache.
4. The [greedy loop](docs/GENERATION.md) selects the highest score. The CLI
   flushes complete characters as they arrive. Generation stops on the end
   token, the output limit or a full context.

<details>
<summary><strong>Model dimensions and Rust example</strong></summary>

The CLI accepts the pinned dense Qwen3 Bonsai 1.7B Q1_0 file. Its
[configuration](docs/CONFIGURATION.md) specifies 2,048 hidden units,
16 query heads, 8 KV heads and 151,669 vocabulary entries. The model's
32,768-token training context exceeds the CLI's current limit.

This standalone kernel example uses the core's [synthetic binary format](docs/FORMAT.md).
The GGUF code uses a separate [Q1Matrix](crates/tacosgpu-core/src/q1.rs) view.

```rust
use tacosgpu_core::{Format, PackedMatrix};

fn main() -> Result<(), tacosgpu_core::Error> {
    let bytes = [0x15, 0x0a];
    let matrix = PackedMatrix::new(Format::Binary, 2, 5, &bytes, &[0.5, 2.0])?;
    let mut output = [0.0; 2];
    matrix.gemv_f32(&[1., 2., -3., 4., 0.5], &mut output)?;
    assert_eq!(output, [-3.75, 15.0]);
    Ok(())
}
```

The core does not allocate the GEMV output or scratch buffer.

</details>

## Memory

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/memory-mobile.png">
    <img src="docs/assets/readme/memory.png" alt="File plus F32 KV cache totals 348.8 MiB at 512 tokens and 684.8 MiB at 2,048 tokens. These calculated sizes exclude workspace and other allocations." width="100%">
  </picture>
</p>

Each token slot costs **224 KiB** in this model's F32 cache.
That is `2 × 28 × 8 × 128 × 4` bytes for keys and values across all layers.
The CLI reserves the full capacity up front. The [NFR-03 rule](docs/MEMORY.md#nfr-03-and-the-kv-cache)
reports KV separately from the 25% working allowance. The full cache
still counts against available memory.

| Component | 512 tokens | 2,048 tokens |
| :--- | ---: | ---: |
| GGUF file | 236.8 MiB | 236.8 MiB |
| F32 KV cache | 112 MiB | 448 MiB |
| **File + cache** | **348.8 MiB** | **684.8 MiB** |

A [OnePlus trial](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
measured 357.84 MiB peak RSS for the 128-token list. The phone had more
than 4 GB of RAM and the process had a 4 GB address-space limit.
At 512 tokens the [session](docs/GENERATION.md)
also needs 8 KiB for state, 91 KiB for workspace and about 592.5 KiB for
scores. The [tokenizer](docs/TOKENIZER.md), input, output and allocator have
additional costs. See the [memory plan](docs/MEMORY.md).

## Validation

### Measured on hardware

| Device and path | Evidence on Bonsai 1.7B Q1_0 | Limit |
| :--- | :--- | :--- |
| [OnePlus 15 CPU](docs/DEVICES.md#cpu-generation) | Native ARM64 at 2.656 tok/s and Chrome WASM SIMD at 1.317 tok/s, 15 input and 128 generated tokens | Different thread counts and scheduling |
| [OnePlus 15 WebGPU](docs/DEVICES.md#webgpu-generation) | Experimental shared KV at 118.72 tok/s and BitGPU at 93.41 tok/s on 128 input and 128 generated tokens | Six timed rounds on Adreno 840v2 |
| [RTX 5070 Ti Laptop](research/prefill/RTX.fr.md) | The optional ordered projection matched the native IDs in all 210 replays of five prompts, with a median paired decode gain of 20.36% over BitGPU | One browser and driver configuration |
| [Intel Xe-LPG](icm/runs/s6-architecture-policy/03-validation.md) | The experimental KV policy improved median paired decode by 4.99% over the opposite KV setting on four matching traces | The Adreno result did not reproduce that gain |

The [OnePlus reference](research/baseline/README.md) also compares
the same 15-token control across ARM, WASM and two WebGPU profiles.
All four paths returned the same 128 IDs. The generic GPU profile lost
to BitGPU and the four-lane experiment won in a separate session.

These are short decode measurements. Compare only within the linked
protocols. [Sustained throughput, quality and mobile coverage](docs/DEVICES.md#remaining-evidence)
still need evidence.

### Correctness and components

| Check | What was verified |
| :--- | :--- |
| [Plain text · L03](features/cli.feature) | 15 input tokens, eight generated IDs matching the reference, exact UTF-8 bytes and `Limit`. |
| [Chat · L04](features/cli.feature) | A 33-token prompt yields `Blue` then `Eos` at context 34. The end token stays out of the answer. |
| [Boundaries · L01, L02, L05](crates/tacosgpu-cli/tests/) | Invalid inputs, split characters, output failures, a full cache and a zero quota. |
| [Scores · S08](docs/SESSION.md#on-the-real-file) | The top five IDs match BitGPU in order for each of 12 tokens. The largest observed absolute difference among the recorded logits is 0.0000287. |
| [Panel experiment · GB07](docs/PANELS.md) | On one OnePlus CPU core, the seven first-block projection calls took a median 20.40 ms versus 80.39 ms at 512 visible IDs. See [native selection](docs/NATIVE.md) for whole-response dispatch. |
| [Full logits · S13](docs/LOGITS.md) | On Linux x86-64 and ARM64, all 57 first choices matched a separate scalar F32 calculation. The maximum absolute error across 8,645,133 scores was 5.72 × 10⁻⁶ on each runner. |
| [Tokenizer · D01–D11](docs/TOKENIZER.md) | Token IDs checked against llama.cpp on 111 small-vocabulary texts and 122 real-model texts. The splitting tests cover 133,481 texts. |

The [BDD matrix](docs/BDD.md) links scenarios to tests. The
[model workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370247)
checks the [S12 score limits](docs/LOGITS.md#measurements-and-limits) on both Linux runners.
The [core workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370248)
also runs eligible tests under WASI with Node.js.
[Browser generation](docs/WEBGPU_GENERATION.md) runs the full model
on supported hardware. The [GPU experiments](research/prefill/README.md)
report their test conditions and limitations.

<details>
<summary><strong>Run the checks and microbenchmarks</strong></summary>

From the checkout, run the workspace tests and Python 3 checks.

```sh
cargo test --workspace --locked --offline
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
```

The default run skips tests that need the real model. With the variable
from the quick start set, run the four CLI tests one at a time.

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

Run the [generation benchmark](docs/BENCHMARK.md) with the verified GGUF
from the quick start. Each trial exports JSON and CSV with load, TTFT,
prefill, decode, peak RSS and available temperatures.

```sh
python3 scripts/benchmark_generation.py --cap-4gb --output artifacts/list
```

The [CPU profile](docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
reports seven projections and grouped attention at 32 and 512 visible tokens.

The [OnePlus rehearsal](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
reached the 128-ID limit on the list and EOS on the chat. The list
skipped 58 even though all 128 choices agreed with the F32 oracle.
A01 remains open on physical 4 GB ARM64 hardware.

</details>

The [edge lab](research/edge/README.md) studies packed projections on hosted ARM64,
x86-64 and desktop Chrome/WASM, plus simulations of cache precision.
[Paper](research/edge/paper/) · [Results in French](research/edge/RESULTS.fr.md) · [Sources](research/edge/SOURCES.md)

## Roadmap

**Web MVP target · S6.** The bar tracks weighted
[backlog completion and ETA](docs/ROADMAP_STATUS.md). The release date depends on correctness, offline use and sustained device tests.

| Stage | Status and next evidence |
| :--- | :--- |
| **S0–S1 · Foundations** | MIT, pinned files, GGUF reader and reference records are available. The [OnePlus baseline](research/baseline/README.md) and KV decision are recorded. Complete the device inventory. |
| **S2 · CPU reference** | The CLI and JSON/CSV benchmark run on ARM64. Validate a physical 4 GB device and finish endurance. |
| **S3 · ARM** | Four-row projections, worker reuse and buffer admission are integrated. Compare with compatible llama.cpp at matched settings. |
| **S4 · Browser** | [WASM and offline HTML](docs/WEB.md) run on desktop. Verify the offline file, cancellation and restart on Android. |
| **S5 · WebGPU** | [Resident decoding](docs/WEBGPU_GENERATION.md) ran on NVIDIA, Intel and Adreno. Extend constrained-adapter and recovery coverage. |
| **S6 · Web MVP** | Extend quality checks and sustained BitGPU comparisons. Finish SDK packaging and 30-minute stability runs. |
| **S7–S9 · Mobile beta** | Validate the 2B hybrid states, test Android and compare paged Q8 KV. |
| **S10+ · Further platforms** | Evaluate iOS, native GPU paths and multiple sessions against real workloads. |

**Mobile research outside the MVP.** The [test plan](TODO.md#mobile-scaling-experiments)
starts with 4B and 9B on OnePlus, then a memory check before attempting
27B. It includes multi-turn conversations, reasoning and post-V1 MoE
expert offloading. [Desktop controls and limitations](research/scaling/README.md)

[Current tasks](TODO.md) · [Product specification](docs/PO.md) · [Device and browser scenarios](features/roadmap.feature)

## Contributing

[Report a problem or suggest a change](https://github.com/jeremienunez/tacosGPU/issues/new/choose).
For a first pull request, the [contribution guide](CONTRIBUTING.md)
covers local checks, branch names and review. The [development guide](docs/DEVELOPMENT.md)
lists the full build and test commands. Please read the [Code of Conduct](CODE_OF_CONDUCT.md)
before participating.

<details>
<summary><strong>Technical documentation</strong></summary>

| Area | References |
| :--- | :--- |
| Model files | [Format](docs/FORMAT.md) · [GGUF](docs/GGUF.md) · [Model](docs/MODEL.md) · [Configuration](docs/CONFIGURATION.md) · [Weights](docs/WEIGHTS.md) |
| Computation | [Operators](docs/OPERATORS.md) · [Positions](docs/POSITIONS.md) · [Attention](docs/ATTENTION.md) · [Block](docs/BLOCK.md) |
| Generation | [Tokenizer](docs/TOKENIZER.md) · [Text](docs/TEXT.md) · [Session](docs/SESSION.md) · [Generation](docs/GENERATION.md) · [CLI](docs/CLI.md) |
| Verification | [Reference](docs/REFERENCE.md) · [Fixtures](fixtures/) · [Scenarios](features/) · [Tests](crates/tacosgpu-core/tests/) |
| Project | [Changelog](CHANGELOG.md) · [Agent instructions](AGENTS.md) · [Context map](CONTEXT.md) · [ICM](icm/CONTEXT.md) · [Active work](icm/active.md) |

</details>

## License

TacosGPU code and documentation are available under the [MIT License](LICENSE).
Keep the license and [third-party notices](THIRD_PARTY_NOTICES) with
redistributed copies. Model weights, tokenizer files and external datasets
retain their own terms. See the [licensing guide](docs/LICENSING.md).

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/logo-ivory.svg">
    <img alt="TacosGPU — FOLD/Dessau" src="docs/assets/readme/logo-ink.svg" width="230">
  </picture>
</p>
