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

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/engine/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/engine/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/engine/dark.svg"><img src="docs/assets/readme/banners/engine/light.svg" alt="Ask from Rust, a terminal or a browser. TacosGPU runs five models, from 1.7B to 27B, on the processor or a graphics card. The weights come once, and your messages stay on your machine." width="100%"></picture>
</p>

**[Try it in your browser](https://jeremienunez.github.io/tacosGPU/)**, with
nothing to install. Your first message downloads the model, <!--facts file-->236.8 MiB<!--/facts-->, from
Hugging Face. The browser keeps it, and your messages stay on your device.

**Experimental.** See the [tested devices](docs/DEVICES.md) and the [known limits](#faq) before choosing a backend.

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

<details>
<summary><strong>Files, contexts and paths as text</strong></summary>

<!--facts file trained file.2b context.2b file.4b context.4b file.9b context.9b file.27b context.27b-->

| Model | File | Context | Command, CPU | Command, graphics card | [Page online](https://jeremienunez.github.io/tacosGPU/) |
| :--- | ---: | ---: | :--- | :--- | :--- |
| Bonsai 1.7B | 236.8 MiB | 32,768 | Yes | Checked | Every device |
| Bonsai 2 2B | 409.3 MiB | 262,144 | Yes | No recorded run | Graphics card |
| Bonsai 2 4B | 905.6 MiB | 262,144 | Yes | Checked | Graphics card |
| Bonsai 2 9B | 1,905 MiB | 262,144 | Yes | Checked | Graphics card |
| Bonsai 2.5 27B | 5,716.2 MiB | 262,144 | Yes | No recorded run | Graphics card of a computer |

<!--/facts-->

The page online runs <!--facts models.run-->Bonsai 1.7B, Bonsai 2 2B, Bonsai 2 4B, Bonsai 2 9B and Bonsai 2.5 27B<!--/facts-->.
Models still closed in its menu: <!--facts models.wait-->None<!--/facts-->.
`--kv-format h4` keeps the [cache in 4 bits](docs/KV_CACHE.md) on the
processor: <!--facts cache.9b.h4-->2.25 GB<!--/facts--> instead of <!--facts cache.9b.f32-->17.18 GB<!--/facts--> for the whole context of the 9B. On the one text
tried, <!--facts first.9b.h4-->98.29<!--/facts--> % of the first choices stayed the same. `f16` and `h2` are there too.
No speed is claimed for the hybrid models on this engine. On phones,
the 9B [answered whole once](icm/runs/s7-site-hybrids/03-validation.md#on-a-phone) on the page.

</details>

[Conversation](docs/CLI.md#hold-a-conversation-of-several-turns) · [Thinking](docs/CLI.md#let-the-model-think-first) · [Long context](docs/MEMORY.md#the-memory-of-a-context) · [Graphics card](docs/NATIVE_CARD.md) · [Smaller cache](docs/KV_CACHE.md)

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

Compare engines within one GPU lab only. Every path made the same error and skipped 58.

[Results and conditions](research/baseline/README.md) · [Devices, longer prompts and desktop cards](docs/DEVICES.md)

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

Expect ` 12, 14,` on stdout, then `stop Limit` on stderr. On x86-64, the first
number can take tens of seconds.

[Ask your own question](docs/CLI.md#ask-a-question) · [Larger models](docs/CLI.md#hybrid-files) · [Graphics card](docs/NATIVE_CARD.md) · [A page that works from the disk](docs/WEB.md#open-a-single-html-file)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/bounce/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/bounce/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/bounce/dark.svg"><img src="docs/assets/readme/banners/bounce/light.svg" alt="A u bounces on an n, higher each time." width="100%"></picture>
</p>

## Generate from Rust

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/rust/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/rust/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/rust/dark.svg"><img src="docs/assets/readme/banners/rust/light.svg" alt="Three calls. with_model opens the file once, prompt turns text into tokens, generate writes the answer to any writer." width="100%"></picture>
</p>

[The whole program, to copy](docs/RUST.md) · [`tacosgpu-cli`](crates/tacosgpu-cli/src/lib.rs)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/hide/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/hide/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/hide/dark.svg"><img src="docs/assets/readme/banners/hide/light.svg" alt="The signs n and u hide and peek out, one after the other." width="100%"></picture>
</p>

## FAQ

<!--facts total.512-->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/start/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/start/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/start/dark.svg"><img src="docs/assets/readme/banners/start/light.svg" alt="Five files and no other, checked by size and SHA-256. 348.8 MiB for the file and its cache at 512 tokens. Offline once the model is fetched. The processor by default, a graphics card in a build of its own." width="100%"></picture>
</p>
<!--/facts-->

[Files accepted](docs/CLI.md#hybrid-files) · [Budget of memory](docs/MEMORY.md#native-buffer-budget) · [Why it stopped](docs/CLI.md#command-contract) · [Graphics card](docs/NATIVE_CARD.md)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/knock/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/knock/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/knock/dark.svg"><img src="docs/assets/readme/banners/knock/light.svg" alt="The signs n and u pass a knock along their line." width="100%"></picture>
</p>

## Architecture

<!--facts blocks vocabulary-->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/path/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/path/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/path/dark.svg"><img src="docs/assets/readme/banners/path/light.svg" alt="The tokenizer turns text into IDs. 28 blocks read them and keep what they saw in a cache. They give 151,669 scores. The highest one is the next token, which goes back in until the answer ends." width="100%"></picture>
</p>
<!--/facts-->

[The path of a token](docs/ARCHITECTURE.md) · [Core, without dependency or `std`](crates/tacosgpu-core/) · [Command](crates/tacosgpu-cli/)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/squeeze/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/squeeze/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/squeeze/dark.svg"><img src="docs/assets/readme/banners/squeeze/light.svg" alt="The signs n and u squeeze up to take less room." width="100%"></picture>
</p>

## Memory

<!--facts file kv.512 total.512 kv.2048 total.2048 slot-->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/memory/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/memory/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/memory/dark.svg"><img src="docs/assets/readme/banners/memory/light.svg" alt="The file takes 236.8 MiB. Its cache adds 112 MiB at 512 tokens, 348.8 MiB in all, and 448 MiB at 2,048 tokens, 684.8 MiB in all. Each token costs 224 KiB." width="100%"></picture>
</p>
<!--/facts-->

[Every item of the plan](docs/MEMORY.md) · [Cache in 16, 4 or 2 bits](docs/KV_CACHE.md) · [Toward a smaller one](research/horizonkv/RESULTS.fr.md)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/copy/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/copy/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/copy/dark.svg"><img src="docs/assets/readme/banners/copy/light.svg" alt="An n and a u make a move, and two others copy it." width="100%"></picture>
</p>

## Validation

<!--facts s13.choices s13.choices s13.scores s08.difference texts.campaign-->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/proof/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/proof/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/proof/dark.svg"><img src="docs/assets/readme/banners/proof/light.svg" alt="57 first choices out of 57 match a separate calculation, over 8,645,133 scores. The largest gap with BitGPU is 0.0000287 on the scores recorded. 133,481 texts are split like the reference tokenizer." width="100%"></picture>
</p>
<!--/facts-->

[Checks, tests and labs](docs/VALIDATION.md) · [Scenarios](docs/BDD.md) · [Full scores](docs/LOGITS.md)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/leapfrog/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/leapfrog/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/leapfrog/dark.svg"><img src="docs/assets/readme/banners/leapfrog/light.svg" alt="The signs n and u play leapfrog and move ahead." width="100%"></picture>
</p>

## Roadmap

<picture>
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress-mobile.svg">
      <img src="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress.svg" alt="Weighted progress and estimated time to the S6 web MVP. View the roadmap." width="100%">
    </picture>
  </a>
</p>

The bar follows the [backlog](TODO.md) at each push. [How it counts](docs/ROADMAP_STATUS.md) · [Product specification](docs/PO.md) · [Device scenarios](features/roadmap.feature)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/tower/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/tower/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/tower/dark.svg"><img src="docs/assets/readme/banners/tower/light.svg" alt="Three n and a u climb on each other to build a tower." width="100%"></picture>
</p>

## Contributing

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/pull-request/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/pull-request/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/pull-request/dark.svg"><img src="docs/assets/readme/banners/pull-request/light.svg" alt="Five steps. Pick a task, branch from main, describe the behavior, check it, open the pull request." width="100%"></picture>
</p>

[Contribution guide](CONTRIBUTING.md) · [Development](docs/DEVELOPMENT.md) · [All the documentation](docs/README.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Open an issue](https://github.com/jeremienunez/tacosGPU/issues/new/choose)

<p align="center">
  <picture><source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/assets/readme/banners/bow/dark-mobile.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/banners/bow/light-mobile.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/banners/bow/dark.svg"><img src="docs/assets/readme/banners/bow/light.svg" alt="The signs n and u take a bow. The last one is late." width="100%"></picture>
</p>

## License

[MIT](LICENSE) for the code and the documentation, with the [third-party notices](THIRD_PARTY_NOTICES).
The models keep [their own terms](docs/LICENSING.md).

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
