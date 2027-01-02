<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/hero/dark-mobile.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/readme/banners/hero/light-mobile.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/hero/dark.svg">
    <img src="docs/assets/readme/banners/hero/light.svg" alt="TacosGPU. Local inference. Within your means. The first line is drawn as the 128 signs of one Q1_0 block, 16 bytes. Two more bytes hold its scale." width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/jeremienunez/tacosGPU/actions/workflows/ci.yml?query=branch%3Amain"><img src="https://github.com/jeremienunez/tacosGPU/actions/workflows/ci.yml/badge.svg?branch=main" alt="Core correctness on main"></a>
  <a href="#quick-start-rust-181"><img src="https://img.shields.io/badge/Rust-1.81%2B-AB390B?logo=rust&amp;labelColor=201E1B" alt="Rust 1.81+"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-17604F?labelColor=201E1B" alt="MIT license"></a>
  <a href="docs/NATIVE.md"><img src="https://img.shields.io/badge/ARM64-NEON-17604F?labelColor=201E1B" alt="ARM64 NEON"></a>
  <a href="docs/WEB.md"><img src="https://img.shields.io/badge/WASM-SIMD-17604F?labelColor=201E1B" alt="WASM SIMD"></a>
  <a href="docs/WEBGPU_GENERATION.md"><img src="https://img.shields.io/badge/WebGPU-WGSL-17604F?labelColor=201E1B" alt="WebGPU WGSL"></a>
</p>

# TacosGPU

**Run Bonsai models locally from Rust, the command line or a browser.**
Five pinned files, [from 1.7B to 27B](#what-runs-today), continue a text or hold a conversation.
Once the weights are on your device, inference works offline.

**[Try it in your browser](https://jeremienunez.github.io/tacosGPU/)**, with
nothing to install. Your first message downloads the model, <!--facts file-->236.8 MiB<!--/facts-->, from
Hugging Face. The browser keeps it, and your messages stay on your device.

**Experimental.** The [pinned Bonsai 1.7B Q1_0](docs/MODEL.md) runs on
native CPU, WebAssembly and WebGPU. Four [hybrid files](docs/CLI.md#hybrid-files),
2B to 27B, run from the command line, and three of them on the page. See
[tested devices](docs/DEVICES.md) and [known limits](#faq) before choosing a backend.

<!--facts file-->
<p align="center">
  <a href="https://jeremienunez.github.io/tacosGPU/"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/answer/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/answer/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/answer/dark.svg"><img src="docs/assets/readme/banners/answer/light.svg" alt="2, 4, 6, 8, 10, goes on with 12, 14, in eight tokens. Open the chat in your browser. The model runs on your device, 236.8 MiB to download first." width="100%"></picture></a>
</p>
<!--/facts-->

<p align="center"><a href="#quick-start-rust-181"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/door-start/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/door-start/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/door-start/dark.svg"><img src="docs/assets/readme/banners/door-start/light.svg" alt="Quick start" width="25%"></picture></a><a href="#generate-from-rust"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/door-rust/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/door-rust/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/door-rust/dark.svg"><img src="docs/assets/readme/banners/door-rust/light.svg" alt="Rust API" width="25%"></picture></a><a href="#measured-on-hardware"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/door-speed/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/door-speed/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/door-speed/dark.svg"><img src="docs/assets/readme/banners/door-speed/light.svg" alt="Speed, measured on a phone" width="25%"></picture></a><a href="https://jeremienunez.github.io/tacosGPU/"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/door-try/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/door-try/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/door-try/dark.svg"><img src="docs/assets/readme/banners/door-try/light.svg" alt="Try it in your browser" width="25%"></picture></a></p>

<p align="center">
  <a href="docs/DEVICES.md">Devices</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <a href="#roadmap">
    <picture>
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress-mobile.svg">
      <img src="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress.svg" alt="Weighted progress and estimated time to the S6 web MVP. View the roadmap." width="100%">
    </picture>
  </a>
</p>

<details>
<summary><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/fold/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/fold/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/fold/dark.svg"><img src="docs/assets/readme/banners/fold/light.svg" alt="One block, folded: 18 bytes. Unfold the 128 weights." width="96%"></picture></summary>

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/unfolded/dark-mobile.svg">
  <source media="(max-width: 600px)" srcset="docs/assets/readme/banners/unfolded/light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/unfolded/dark.svg">
  <img src="docs/assets/readme/banners/unfolded/light.svg" alt="One Q1_0 block, unfolded. An arch is plus, a bowl is minus. 128 signs fill 16 bytes and one binary16 scale takes the last 2. The same 128 weights take 512 bytes in F32." width="100%">
</picture>

</details>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/dance/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/dance/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/dance/dark.svg"><img src="docs/assets/readme/banners/dance/light.svg" alt="The signs n and u dance and swap places." width="100%"></picture>
</p>

## What runs today

<!--facts file file.2b file.4b file.9b file.27b-->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/family/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/family/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/family/dark.svg"><img src="docs/assets/readme/banners/family/light.svg" alt="Five arches with the areas of the files. Online on every device: Bonsai 1.7B, 236.8 MiB. Online with a graphics card: 2B, 409.3 MiB, 4B, 905.6 MiB, and 9B, 1,905 MiB. Command line only: 27B, 5,716.2 MiB." width="100%"></picture>
</p>
<!--/facts-->

<!--facts file trained file.2b context.2b file.4b context.4b file.9b context.9b file.27b context.27b-->

| Model | File | Context | Command, CPU | Command, graphics card | [Page online](https://jeremienunez.github.io/tacosGPU/) |
| :--- | ---: | ---: | :--- | :--- | :--- |
| Bonsai 1.7B | 236.8 MiB | 32,768 | Yes | Checked | Every device |
| Bonsai 2 2B | 409.3 MiB | 262,144 | Yes | No recorded run | Graphics card |
| Bonsai 2 4B | 905.6 MiB | 262,144 | Yes | Checked | Graphics card |
| Bonsai 2 9B | 1,905 MiB | 262,144 | Yes | Checked | Graphics card |
| Bonsai 2.5 27B | 5,716.2 MiB | 262,144 | Yes | No recorded run | No |

<!--/facts-->

- **Conversation:** `--chat --turns` takes several turns. With `--think`, the hybrid
  models [think before they answer](docs/CLI.md#let-the-model-think-first). The page does both.
- **Long context:** the file sets the limit, and a card takes memory as the text grows.
  For a short text at its full context, the 4B held <!--facts held.4b whole.4b-->[1.24 GB instead of 18.39 GB](research/hybrid/engine/KV-ROOM.md)<!--/facts-->.
- **Card without a browser:** the [native command](docs/NATIVE_CARD.md) follows the
  plan and the shaders of the page, on Vulkan.
- **Smaller cache:** `--kv-format h4` keeps the [cache in 4 bits](docs/KV_CACHE.md) on the
  processor: <!--facts cache.9b.h4-->2.25 GB<!--/facts--> instead of <!--facts cache.9b.f32-->17.18 GB<!--/facts--> for the whole context of the 9B. On the one text
  tried, <!--facts first.9b.h4-->98.29<!--/facts--> % of the first choices stayed the same. `f16` and `h2` are there too.

No speed is claimed for the hybrid models on this engine. On phones,
the 9B [answered whole once](icm/runs/s7-site-hybrids/03-validation.md#on-a-phone) on the page. The 2B and the 4B have no record there yet.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/fight/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/fight/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/fight/dark.svg"><img src="docs/assets/readme/banners/fight/light.svg" alt="The signs n and u fight. The u lands upside down, one bit flipped." width="100%"></picture>
</p>

## Measured on hardware

**OnePlus 15 · Bonsai 1.7B Q1_0.** All four paths completed the same
15-token prompt with the same 128 output IDs at context 512. The race
plays the two GPU labs at their measured speed, first token included.

<!--facts four.taco.rate four.bit.rate generic.taco.rate generic.bit.rate-->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/race/dark-mobile.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/readme/banners/race/light-mobile.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/race/dark.svg">
    <img src="docs/assets/readme/banners/race/light.svg" alt="128 tokens at measured speed. Four-lane lab: TacosGPU 127.24 and BitGPU 98.34 tokens per second. Generic lab: TacosGPU 78.79 and BitGPU 99.58." width="100%">
  </picture>
</p>
<!--/facts-->

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/measurements/dark-mobile.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/readme/banners/measurements/light-mobile.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/measurements/dark.svg">
    <img src="docs/assets/readme/banners/measurements/light.svg" alt="Decode speed, first token and full request of the four paths, in three arches: CPU, four-lane GPU lab, generic GPU lab. The same figures follow as text." width="100%">
  </picture>
</p>

<details>
<summary><strong>The same figures as text</strong></summary>

<!--facts native.rate native.first native.whole wasm.rate wasm.first wasm.whole four.taco.rate four.taco.first four.taco.whole four.bit.rate four.bit.first four.bit.whole generic.taco.rate generic.taco.first generic.taco.whole generic.bit.rate generic.bit.first generic.bit.whole-->

| Path | Engine | Decode, tok/s | First token | 128 tokens in |
| :--- | :--- | ---: | ---: | ---: |
| [ARM64 CPU](docs/NATIVE.md) · four threads | TacosGPU | 2.66 | 4.04 s | 51.86 s |
| [Chrome WASM SIMD](docs/WEB.md) · one worker | TacosGPU | 1.32 | 7.42 s | 103.82 s |
| [Adreno WebGPU](research/baseline/README.md) · four-lane lab | TacosGPU | 127.24 | 59.1 ms | 1.06 s |
| | BitGPU | 98.34 | 191.6 ms | 1.48 s |
| [Adreno WebGPU](research/baseline/README.md) · generic lab | TacosGPU | 78.79 | 64.8 ms | 1.68 s |
| | BitGPU | 99.58 | 193 ms | 1.48 s |

<!--/facts-->

Medians of five timed runs after warm-up.

</details>

Compare engines within one GPU lab only. The two GPU experiments
used INT8 activations in separate sessions. The CPU paths used F32.
All paths reproduced the same error in the even-number sequence,
skipping 58.

[Full results and conditions](research/baseline/README.md) · [Device coverage](docs/DEVICES.md)

<details>
<summary><strong>Longer prompts and desktop GPU experiments</strong></summary>

| Experiment | Observation | Scope |
| :--- | :--- | :--- |
| [OnePlus 15 · KV sharing](docs/DEVICES.md#webgpu-generation) | <!--facts sharing.taco sharing.bit-->118.72 tok/s with sharing and 93.41 tok/s<!--/facts--> with BitGPU | Six paired rounds with 128 input and 128 output tokens |
| [RTX 5070 Ti Laptop](research/prefill/RTX.fr.md) | The optional ordered projection matched all <!--facts replays rtx-->210 replays. Median paired decode was 20.36%<!--/facts--> faster than BitGPU. | Five prompts, one browser and driver configuration |
| [Intel Xe-LPG](icm/runs/s6-architecture-policy/03-validation.md) | The experimental KV policy improved median paired decode by <!--facts intel-->4.99%<!--/facts--> over the opposite KV setting. | Four matching traces. The Adreno trial did not reproduce that gain. |

These are short runs. [Sustained throughput, quality and mobile coverage](docs/DEVICES.md#remaining-evidence)
still need evidence.

</details>

## Quick start (Rust 1.81+)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/steps/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/steps/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/steps/dark.svg"><img src="docs/assets/readme/banners/steps/light.svg" alt="Four arches, Clone, Build, Fetch and Run, with a sign hopping on each: n, u, n, u." width="100%"></picture>
</p>

You need Linux, Git, Rust 1.81+ with Cargo, Bash, curl and GNU coreutils.
Only the first and the third step use the network.

1. **Clone** the repository.

   ```sh
   git clone https://github.com/jeremienunez/tacosGPU.git
   cd tacosGPU
   ```

2. **Build** the command, offline.

   ```sh
   cargo build --release --locked --offline -p tacosgpu-cli
   ```

3. **Fetch** the [pinned files](docs/MODEL.md), <!--facts file-->236.8 MiB<!--/facts--> for the GGUF. The script puts
   them outside the checkout and verifies their sizes and SHA-256 digests.

   ```sh
   bash scripts/fetch_pinned_model.sh "$HOME/tacosgpu-models"
   export TACOSGPU_BONSAI_GGUF="$HOME/tacosgpu-models/Bonsai-1.7B-Q1_0.gguf"
   ```

4. **Run** it, and let it go on with the list. `printf` adds no newline to the prompt.

   ```sh
   printf '%s' '2, 4, 6, 8, 10,' | target/release/tacosgpu \
     --model "$TACOSGPU_BONSAI_GGUF" --context 34 --max-new-tokens 8
   ```

Expect ` 12, 14,` on stdout, including the leading space and no final
newline. The CLI writes `stop Limit` to stderr. This is the [reference sequence](features/cli.feature)
of the tests. On x86-64, the default scalar path can take tens of seconds
to print the first number.

**Next:** [ask your own question](docs/CLI.md), [hold a conversation](docs/CLI.md#hold-a-conversation-of-several-turns),
[take a larger model](docs/CLI.md#hybrid-files) or [use your graphics card](docs/NATIVE_CARD.md).

<details>
<summary><strong>Chat, threads and context limits</strong></summary>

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
The CLI accepts a capacity from 1 token to the context length that the file
declares, and rejects an oversized prompt without truncating it.

Both numbers are optional. Without `--context`, the model file gives the
context, <!--facts trained-->32,768<!--/facts--> tokens for the 1.7B. Without `--max-new-tokens`, the
answer goes to the end of the text or of that context. A full 1.7B context
holds <!--facts kv.trained-->7,168 MiB<!--/facts--> of cache. On a small machine, give `--context` or
`--memory-budget-bytes`.

See the [CLI guide](docs/CLI.md) for system messages, token tracing, exit
codes and exact test commands.

</details>

### Try the browser build

The [page online](https://jeremienunez.github.io/tacosGPU/) runs the engine as
is. To keep a copy that works from the disk, extract `TacosGPU.html`
from the `TacosGPU-standalone` artifact in
[Core correctness](https://github.com/jeremienunez/tacosGPU/actions/workflows/ci.yml).
Open the file, select the local Bonsai GGUF and press **Générer**.
The page reports the active backend. It includes the license notices
and runs offline. The weights stay on your device.
See [build instructions](docs/WEB.md#build-the-offline-page).

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/bounce/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/bounce/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/bounce/dark.svg"><img src="docs/assets/readme/banners/bounce/light.svg" alt="A u bounces on an n, higher each time." width="100%"></picture>
</p>

## Generate from Rust

The [`tacosgpu-cli` library](crates/tacosgpu-cli/src/lib.rs) streams
generated text to any `std::io::Write` destination. Start in the
`tacosGPU` directory with `TACOSGPU_BONSAI_GGUF` set in the same shell.
Move up one directory before creating the project to keep it outside
the TacosGPU workspace.

```sh
cd ..
cargo new --edition 2021 bonsai-client
cd bonsai-client
```

Add this line under the existing `[dependencies]` in `Cargo.toml`.
Cargo reads the crate directly from the clone. Adjust the path if you renamed it.

```toml
tacosgpu-cli = { path = "../tacosGPU/crates/tacosgpu-cli" }
```

Replace `src/main.rs` with the following code.

```rust
use std::{env, io, path::Path};
use tacosgpu_cli::{with_model, Mode};

fn main() -> tacosgpu_cli::Result<()> {
    let file = env::var_os("TACOSGPU_BONSAI_GGUF").ok_or("Set TACOSGPU_BONSAI_GGUF")?;

    with_model(Path::new(&file), 34, |model| {
        let ids = model.prompt("2, 4, 6, 8, 10,".as_bytes(), Mode::Plain)?;
        model.generate(&ids, 8, false, io::stdout().lock(), io::stderr().lock())
    })
}
```

```sh
cargo run --release --offline
```

The program emits the same ` 12, 14,` continuation as the CLI.
[`with_model`](crates/tacosgpu-cli/src/model.rs) keeps the weights and
tokenizer alive for the closure. The context holds 34 tokens and the
output limit is eight. The `false` argument disables token ID tracing.
To collect bytes instead of printing them, pass a mutable reference to
a `Vec<u8>` in place of `io::stdout().lock()`. Run repository commands
from the `tacosGPU` directory.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/hide/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/hide/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/hide/dark.svg"><img src="docs/assets/readme/banners/hide/light.svg" alt="The signs n and u hide and peek out, one after the other." width="100%"></picture>
</p>

## FAQ

<details>
<summary><strong>Can I load a different GGUF?</strong></summary>

No. Each path accepts exact files, checked by size and SHA-256. If verification
fails, run the download command again.

The command line takes the [Bonsai 1.7B Q1_0](docs/MODEL.md) and four
[hybrid files](docs/CLI.md#hybrid-files), Ternary-Bonsai-2 2B, 4B and 9B and
Ternary-Bonsai-2.5 27B. It computes them on the CPU, one token at a time,
or on a [graphics card](docs/NATIVE_CARD.md) in a build of its own. It takes plain text, or a [conversation](docs/CLI.md#hold-a-conversation-of-several-turns)
with `--chat`, where they can think before they answer. The
[home page](docs/WEB.md#home-page) runs the 2B, the 4B and the 9B on a graphics
card, with the same conversation. No speed is claimed for them. From the
checkout, fetch the smallest one and run it.

```sh
bash scripts/fetch_hybrid_model.sh 2b "$HOME/tacosgpu-models"
printf '%s' '2, 4, 6, 8, 10,' | target/release/tacosgpu \
  --model "$HOME/tacosgpu-models/Ternary-Bonsai-2-2B-PTQ1_0.gguf" \
  --context 64 --max-new-tokens 8
```

It prints ` 12, 14,`, like the 1.7B. On one prompt per file, the engine is
[compared with the reference runtime](docs/HYBRID.md#what-was-measured) over 48 tokens.

The [page online](https://jeremienunez.github.io/tacosGPU/) runs <!--facts models.run-->Bonsai 1.7B, Bonsai 2 2B, Bonsai 2 4B and Bonsai 2 9B<!--/facts-->,
the larger ones on a graphics card. Still closed in its menu: <!--facts models.wait-->Bonsai 2.5 27B<!--/facts-->.
The [4B, 9B and 27B measurements](research/scaling/README.md) used
external inference engines on desktop.

</details>

<details>
<summary><strong>How much RAM do I need?</strong></summary>

At 512 slots, file and F32 cache total <!--facts total.512-->**348.8 MiB**<!--/facts--> before workspace
and runtime costs. Use the [native memory plan](docs/MEMORY.md#native-buffer-budget)
to check a buffer budget. Validation on a physical 4 GB ARM64 device is pending.

</details>

<details>
<summary><strong>Does my GPU accelerate the Rust example?</strong></summary>

This Rust example and the usual CLI build use the CPU. A [second build of the
command](docs/NATIVE_CARD.md) computes on a graphics card with `--backend gpu`. The [browser build](docs/WEB.md#open-a-single-html-file)
requests WebGPU and displays the selected backend. Insufficient GPU
limits or missing browser features can select WASM instead.

</details>

<details>
<summary><strong>Can I work offline?</strong></summary>

Yes. After fetching the model, native generation needs no network.
The standalone HTML file also runs locally with the GGUF you select.

</details>

<details>
<summary><strong>Why did generation stop?</strong></summary>

`Limit` means the output quota was reached. `Eos` means the model
finished. `ContextFull` means the prompt and the answer filled the
context. See [CLI options and errors](docs/CLI.md) for the other cases.

</details>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/knock/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/knock/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/knock/dark.svg"><img src="docs/assets/readme/banners/knock/light.svg" alt="The signs n and u pass a knock along their line." width="100%"></picture>
</p>

## Architecture

<!--facts blocks vocabulary-->
<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/architecture-mobile.png">
    <img src="docs/assets/readme/architecture.png" alt="The tokenizer turns text into IDs. The 28 transformer blocks and output projection produce 151,669 scores. The greedy sampler feeds each selected token back into the session until it stops." width="100%">
  </picture>
</p>
<!--/facts-->

The [CLI](crates/tacosgpu-cli/) owns the model file, input and working buffers.
The dependency-free [Rust core](crates/tacosgpu-core/) runs with `no_std`.

1. The [loader](docs/WEIGHTS.md) reads the GGUF directory and borrows the
   compressed Q1_0 weights directly from the file buffer.
2. The [tokenizer](docs/TOKENIZER.md) encodes plain text or a [chat template](docs/TEXT.md).
   Marker strings inside a user message stay ordinary text.
3. The [session](docs/SESSION.md) advances each token through all <!--facts blocks-->28<!--/facts--> blocks
   and saves its keys and values in a fixed-capacity cache.
4. The [greedy loop](docs/GENERATION.md) selects the highest score. The CLI
   flushes complete characters as they arrive. Generation stops on the end
   token, the output limit or a full context.

<details>
<summary><strong>Model dimensions and a low-level Rust matrix example</strong></summary>

These are the dimensions of the dense Qwen3 Bonsai 1.7B Q1_0 file. The
[hybrid files](docs/HYBRID.md) have a graph of their own. The 1.7B
[configuration](docs/CONFIGURATION.md) specifies <!--facts hidden heads kv_heads vocabulary-->2,048 hidden units,
16 query heads, 8 KV heads and 151,669<!--/facts--> vocabulary entries. The
model's <!--facts trained-->32,768<!--/facts-->-token training context is the CLI's limit, read in the file.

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

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/squeeze/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/squeeze/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/squeeze/dark.svg"><img src="docs/assets/readme/banners/squeeze/light.svg" alt="The signs n and u squeeze up to take less room." width="100%"></picture>
</p>

## Memory

<!--facts total.512 total.2048-->
<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/memory-mobile.png">
    <img src="docs/assets/readme/memory.png" alt="File plus F32 KV cache totals 348.8 MiB at 512 tokens and 684.8 MiB at 2,048 tokens. These calculated sizes exclude workspace and other allocations." width="100%">
  </picture>
</p>
<!--/facts-->

Each token slot costs <!--facts slot-->**224 KiB**<!--/facts--> in this model's F32 cache.
That is `2 × 28 × 8 × 128 × 4` bytes for keys and values across all layers.
The CLI asks for the room of the whole context at once, and
[takes the memory as the text fills it](docs/MEMORY.md#the-memory-of-a-context). This
was checked on a Linux desktop, not on a phone. A budget counts the whole
context. The [NFR-03 rule](docs/MEMORY.md#nfr-03-and-the-kv-cache)
reports KV separately from the 25% working allowance. The full cache
still counts against available memory.

<!--facts context file file kv.512 kv.2048 total.512 total.2048-->

| Component | 512 tokens | 2,048 tokens |
| :--- | ---: | ---: |
| GGUF file | 236.8 MiB | 236.8 MiB |
| F32 KV cache | 112 MiB | 448 MiB |
| **File + cache** | **348.8 MiB** | **684.8 MiB** |

<!--/facts-->

A [OnePlus trial](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
measured <!--facts peak-->357.84 MiB<!--/facts--> peak RSS for the 128-token list. The phone had more
than 4 GB of RAM and the process had a 4 GB address-space limit.
At 512 tokens the [session](docs/GENERATION.md)
also needs <!--facts state workspace scores-->8 KiB for state, 91 KiB for workspace and about 592.5 KiB<!--/facts--> for
scores. The [tokenizer](docs/TOKENIZER.md), input, output and allocator have
additional costs. See the [memory plan](docs/MEMORY.md).

**Toward a smaller cache.** The engine stores F32 unless
[`--kv-format`](docs/KV_CACHE.md) asks for 16, 4 or 2 bits. A [study of the 1.7B](research/horizonkv/RESULTS.fr.md)
rounded its cache over 512 positions and compared the first choices with
F32. Each of its two pairs of texts has <!--facts probe.positions-->1,024<!--/facts--> positions.
An 8-bit cache with one scale per channel and per page of 16 positions
kept <!--facts probe.first probe.second-->1,021 and 1,024<!--/facts--> of them. At 2,048 tokens it
would take <!--facts kv8.2048 kv.2048-->128.5 MiB instead of 448 MiB<!--/facts-->. None of the forms
on 3, 4 or 6 bits met both [thresholds](research/horizonkv/criteria.md).
[Longer contexts and the hybrid files](research/kv-threshold/criteria.md) come before any change.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/copy/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/copy/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/copy/dark.svg"><img src="docs/assets/readme/banners/copy/light.svg" alt="An n and a u make a move, and two others copy it." width="100%"></picture>
</p>

## Validation

<details>
<summary><strong>Correctness checks, reference scores and device limits</strong></summary>

<!--facts blocks s08.difference kv.512-->
<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme/evidence-mobile.png">
    <img src="docs/assets/readme/evidence.png" alt="Bonsai has 28 transformer blocks. S08 observed a maximum absolute difference of 0.0000287 on sampled logits versus BitGPU. The F32 cache at 512 tokens takes 112 MiB." width="100%">
  </picture>
</p>
<!--/facts-->

[S08](docs/SESSION.md#on-the-real-file) compares <!--facts s08.scores-->154<!--/facts--> recorded scores per token
for one 12-token input. The [cache size](#memory) is calculated from the model dimensions.


| Check | What was verified |
| :--- | :--- |
| [Plain text · L03](features/cli.feature) | 15 input tokens, eight generated IDs matching the reference, exact UTF-8 bytes and `Limit`. |
| [Chat · L04](features/cli.feature) | A 33-token prompt yields `Blue` then `Eos` at context 34. The end token stays out of the answer. |
| [Boundaries · L01, L02, L05](crates/tacosgpu-cli/tests/) | Invalid inputs, split characters, output failures, a full cache and a zero quota. |
| [Scores · S08](docs/SESSION.md#on-the-real-file) | The top five IDs match BitGPU in order for each of 12 tokens. The largest observed absolute difference among the recorded logits is <!--facts s08.difference-->0.0000287<!--/facts-->. |
| [Panel experiment · GB07](docs/PANELS.md) | On one OnePlus CPU core, the seven first-block projection calls took a median <!--facts panels.rows panels.scalar-->20.40 ms versus 80.39 ms<!--/facts--> at 512 visible IDs. See [native selection](docs/NATIVE.md) for whole-response dispatch. |
| [Full logits · S13](docs/LOGITS.md) | On Linux x86-64 and ARM64, all <!--facts s13.choices-->57<!--/facts--> first choices matched a separate scalar F32 calculation. The maximum absolute error across <!--facts s13.scores s13.error-->8,645,133 scores was 5.72<!--/facts--> × 10⁻⁶ on each runner. |
| [Tokenizer · D01–D11](docs/TOKENIZER.md) | Token IDs checked against llama.cpp on <!--facts texts.small texts.real texts.campaign-->111 small-vocabulary texts and 122 real-model texts. The splitting tests cover 133,481<!--/facts--> texts. |

The [BDD matrix](docs/BDD.md) links scenarios to tests. The
[model workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370247)
checks the [S12 score limits](docs/LOGITS.md#measurements-and-limits) on both Linux runners.
The [core workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370248)
also runs eligible tests under WASI with Node.js.
[Browser generation](docs/WEBGPU_GENERATION.md) runs the full model
on supported hardware. The [GPU experiments](research/prefill/README.md)
report their test conditions and limitations.

</details>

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

The benchmark takes rows (up to <!--facts bench.rows bench.columns bench.iterations-->4,096), columns (8,192), iterations (1,000<!--/facts-->)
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

The [hybrid mobile lab](research/hybrid/README.md) ran the 4B and 9B
ternary files on a phone GPU. There TacosGPU handles the streaming import
and BitGPU computes the tokens. It is separate from
[what runs today](#what-runs-today), where TacosGPU computes the tokens itself.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/leapfrog/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/leapfrog/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/leapfrog/dark.svg"><img src="docs/assets/readme/banners/leapfrog/light.svg" alt="The signs n and u play leapfrog and move ahead." width="100%"></picture>
</p>

## Roadmap

**Web MVP target · S6.** The [progress bar](docs/ROADMAP_STATUS.md) tracks
weighted backlog items. Release depends on correctness, offline use and
sustained device tests. The points below follow the [backlog](TODO.md).

| Stage | Points | Runs today | Still open |
| :--- | ---: | :--- | :--- |
| **S0 · Foundations** | <!--facts stage.s0-->27 of 28<!--/facts--> | Pinned files, reference records, [phone baseline](research/baseline/README.md) | Inventory of the target devices |
| **S1 · Files** | <!--facts stage.s1-->10 of 10<!--/facts--> | GGUF reader, borrowed weights | Nothing |
| **S2 · CPU reference** | <!--facts stage.s2-->57 of 62<!--/facts--> | Command line, JSON and CSV benchmark, ARM64 | A physical 4 GB device, the 30-minute run |
| **S3 · ARM** | <!--facts stage.s3-->5 of 10<!--/facts--> | Four-row projections, shared workers | Comparison with llama.cpp at matched settings |
| **S4 · Browser** | <!--facts stage.s4-->5 of 10<!--/facts--> | [Page online](https://jeremienunez.github.io/tacosGPU/) and [offline HTML](docs/WEB.md) | Offline file, cancellation and restart on Android |
| **S5 · WebGPU** | <!--facts stage.s5-->0 of 8<!--/facts--> | [Resident decoding](docs/WEBGPU_GENERATION.md) on NVIDIA, Intel and Adreno | Limited adapters, recovery |
| **S6 · Web MVP** | <!--facts stage.s6-->0 of 10<!--/facts--> | Nothing closed yet | Quality and sustained comparisons, 30-minute stability |
| **S7–S9 · Mobile beta** | – | 2B, 4B and 9B on the page, 27B on the command line, [conversation and thinking](docs/CLI.md#let-the-model-think-first) | Records on phones, effect of a [smaller cache](docs/KV_CACHE.md) |
| **S10+ · Further platforms** | – | [Native command](docs/NATIVE_CARD.md) on Vulkan | iOS, multiple sessions |

A stage earns its points when a task closes, so S5 reads zero while its code already runs.

**Mobile research outside the MVP.** The [test plan](TODO.md#mobile-scaling-experiments)
covers the larger models on a phone, a memory check before the 27B, and expert
offloading after the first version. [Desktop controls and limitations](research/scaling/README.md)

[Current tasks](TODO.md) · [Product specification](docs/PO.md) · [Device and browser scenarios](features/roadmap.feature)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/tower/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/tower/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/tower/dark.svg"><img src="docs/assets/readme/banners/tower/light.svg" alt="Three n and a u climb on each other to build a tower." width="100%"></picture>
</p>

## Contributing

Found a problem, or have an idea? [Open an issue](https://github.com/jeremienunez/tacosGPU/issues/new/choose).
For a first pull request:

1. **Pick** a task in the [backlog](TODO.md), or agree on one in an issue.
2. **Branch** from `main`, as in `feature/tg-003-docs`. The task ID goes [in the name](CONTRIBUTING.md#branch-names).
3. **Describe** a change of behavior in a [scenario](docs/BDD.md), before its code.
4. **Check** it. Nothing here downloads a model.

   ```sh
   python3 scripts/check_icm.py
   python3 scripts/check_layout.py
   python3 scripts/check_bdd.py
   python3 scripts/readme_facts.py
   cargo test --workspace --locked --offline
   ```

5. **Open** the pull request with the commands you ran and what is left to check.

The [contribution guide](CONTRIBUTING.md) has the full list of checks and the review, and the
[development guide](docs/DEVELOPMENT.md) the builds. Please read the [Code of Conduct](CODE_OF_CONDUCT.md)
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

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/bow/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/bow/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/bow/dark.svg"><img src="docs/assets/readme/banners/bow/light.svg" alt="The signs n and u take a bow. The last one is late." width="100%"></picture>
</p>

## License

| What | Terms |
| :--- | :--- |
| Code and documentation of TacosGPU | [MIT License](LICENSE) |
| Third-party parts | [Notices](THIRD_PARTY_NOTICES), to keep with the license in redistributed copies |
| Model weights, tokenizer files, external datasets | Their own terms, listed in the [licensing guide](docs/LICENSING.md) |

The repository holds no model weights.

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/logo-ivory.svg">
    <img alt="TacosGPU — FOLD/Dessau" src="docs/assets/readme/logo-ink.svg" width="230">
  </picture>
</p>

<p align="center">
  <a href="https://jeremienunez.github.io/tacosGPU/"><picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/wall/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/wall/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/wall/dark.svg"><img src="docs/assets/readme/banners/wall/light.svg" alt="TacosGPU. Local inference. Within your means. A wall of signs spells this sentence in bits. Open the page online." width="100%"></picture></a>
</p>
