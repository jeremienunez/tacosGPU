# TacosGPU

**Rust-first edge inference engine — experimental core, pre-MVP.**

Mission: run compact language models on ARM CPUs, phones and browsers, with bounded memory and evidence-based improvements in sustained throughput and energy. CUDA and server throughput are not the first milestone.

## Status

| Component | State |
|---|---|
| Product and engineering specification | Written |
| Dependency-free, no_std Rust core | Build and workspace tests passed on Linux x86-64/ARM64 |
| Synthetic binary and ternary GEMV, scalar F32 and int8 reference | Implemented; Rust tests passed on Linux x86-64/ARM64 |
| Portable int8 bit-plane/popcount kernel | Implemented; Rust tests passed, performance validation pending |
| Memory component ledger | Implemented; Rust tests passed on Linux x86-64/ARM64 |
| Memory accounting of a model file | Weights, scales, stored tokenizer, one row of logits and KV cache counted from the directory alone; [figures of the pinned model](docs/MEMORY.md) equal in Rust and in an independent Python computation on Linux x86-64/ARM64 (M08). Arithmetic, not measured memory |
| Gherkin requirements and linked tests | [The registry](scripts/check_bdd.py) maps 106 scenarios to Rust tests. The [BDD matrix](docs/BDD.md) lists 11 planned scenarios. |
| Independent mathematical oracle and BDD registry check | Executed in Python |
| Formatting, lints and minimum Rust version | CI checks the workspace with `rustfmt`, Clippy with warnings denied, and Rust 1.81 on Linux x86-64. |
| GGML Q1_0 tensor payload | Borrowed block decoder and F32 projection tested on Linux x86-64/ARM64 |
| GGUF v3 directory reader (F32, F16, Q1_0 tensors) | Implemented with synthetic and hostile fixtures; platform status in the [BDD matrix](docs/BDD.md) |
| Pinned Bonsai 1.7B Q1_0 file | [Pins, fetch script and reference manifest](docs/MODEL.md); its directory read by the Rust reader agrees with the reference on Linux x86-64/ARM64 (G01) |
| Reference tokens and logits of the pinned model | [Recorded from llama.cpp](docs/REFERENCE.md) for 20 fixed prompts. [S12](docs/GENERATION.md) matches the generated IDs for two continuations. TG-006 still needs independent F32 logit thresholds. |
| Reference operators on one row of values | RMS normalization, gated activation, softmax and residual addition, with a square root and an exponential of the crate's own. [The same 32-bit words](docs/OPERATORS.md) on Linux x86-64, ARM64 and WASM32, written by an independent oracle (O01 to O07). No model file is read by them yet |
| Embedding lookup and rotary positions | The rows that tokens name in a 1-bit table, and the rotation that gives queries and keys their position, with the extended positions (YaRN) of the pinned model and a logarithm, a sine and a cosine of the crate's own. [The same 32-bit words](docs/POSITIONS.md) on Linux x86-64, ARM64 and WASM32, written by an independent oracle (P01 to P07). No model file is read by them yet |
| Grouped-query attention | What one token takes from the tokens that it sees, with heads of queries that share heads of keys and values as the pinned model has: 16 on 8. [The same 32-bit words](docs/ATTENTION.md) on Linux x86-64, ARM64 and WASM32, written by an independent oracle (C01 to C06). No model file is read by it yet |
| Configuration of a model file | What the file of a dense Qwen3 fixes about the computation, read from its directory alone: its figures, the plan of its attention and of its positions, and the tensors that a block needs, each stored as the engine reads it. A key or a tensor that the engine does not read gives no configuration. [The same lines](docs/CONFIGURATION.md) in Rust and in an independent Python computation (R01 to R05). It reads no weight |
| Weights of a model file | Each table and each gain of the file of a dense Qwen3, given as a view that the operators read: nothing is copied. Every payload must be whole and every scale and gain a finite number, checked once at reading; a file that fails gives no weight, and the refusal names the tensor. [The same views](docs/WEIGHTS.md) in Rust and in an independent Python computation on a small model, and every weight of the pinned file equal to what the reference reader saw, on Linux x86-64/ARM64 (V01 to V04) |
| One token through one block | The product of a 1-bit table by a row of values, then the operators put together in the order of a block of a dense Qwen3, and the scores of the output from the last state. The caller owns every row; the working row is counted. [The same 32-bit words](docs/BLOCK.md) in Rust and in an independent Python computation on a small model (B01 to B06). On the pinned file, the first block on 12 tokens is within 0.0001 of what another engine, BitGPU, computes (B07). The row below chains the blocks |
| Tokenizer of a model file | From a text to the tokens of the pinned model and from a token back to its bytes, with the lists left in the file and every row lent by the caller. The markers of a text are read in one of three ways. [The tokens of llama.cpp](docs/TOKENIZER.md) at the pinned revision for 111 texts with a small vocabulary and 122 with the real one, and its cut into pieces for 133,481 texts, with each of two tables of the classes of characters (D01 to D11). The template and a text put back together from several tokens are in the row below |
| The tokens of a text through every block | A cache keeps the key and the value of each token in each block, in a row that the caller lends: its length is known for a context before anything is lent, and never grows. One call takes a token through every block. A full cache refuses the next token and says so; a refused token leaves the cache as it was. [The same 32-bit words](docs/SESSION.md) in Rust and in an independent Python computation for two texts on a small model, without a request for memory (S02 to S07). On the pinned file, the scores of 12 tokens after the 28 blocks are within 0.0002 of what BitGPU computes, the five highest in the same order (S08). It takes numbers of tokens, not a text, and chooses no token |
| A conversation written for the model, and a text from its tokens | The chat template that the pinned file stores is recognised by its SHA-256, and the engine writes its layout: the messages of a conversation become the tokens that llama.cpp gives when it runs that template. A marker that a person typed in a message is text, never the token that ends a turn. The parts of a text are joined before the cut, and the bytes of tokens come out as whole characters. A row that is too short refuses and says its length: nothing is shortened. [The tokens of llama.cpp](docs/TEXT.md) at the pinned revision for 31 conversations with a small vocabulary and 33 with the real one, without a request for memory (X01 to X09). On the pinned file, a conversation goes from its two messages through the 28 blocks to the text of the whole answer that the reference run recorded, `Blue` (X10). X10 uses one template and supplies the recorded token |
| [Greedy generation](docs/GENERATION.md) | Bounded CPU loop and two alternating sessions. The pinned test compares eight tokens up to a limit and one token followed by EOS. [Bonsai passed on x86-64 and native ARM64](https://github.com/jeremienunez/tacosGPU/actions/runs/52098617736). The 4 GB device trial remains open. |
| [Local CPU CLI](docs/CLI.md) | One plain prompt or chat turn using the pinned Bonsai GGUF. Streams UTF-8 to stdout and reports the stop reason on stderr. [L01–L05 passed on Linux x86-64 and native ARM64](icm/runs/s2-cli/03-validation.md#native-linux-checks). |
| WASM32 core | Compiles; the tests that need neither the model file nor the campaign of texts also run as 32-bit WebAssembly under WASI with Node.js, with each table of the classes of characters; browser execution not tested |
| ARM NEON / WASM SIMD / WebGPU / Android / iOS | Planned |

The binary and ternary formats of `PackedMatrix` support synthetic kernel experiments. The separate `Q1Matrix` view reads a GGML Q1_0 payload when supplied its dimensions and exact byte range. `Gguf` validates the directory of a GGUF v3 file without allocating and supplies both. The directory of the [pinned Bonsai file](docs/MODEL.md) is compared with an independent reference (G01). What llama.cpp computes on that file for fixed prompts is [recorded](docs/REFERENCE.md) for later comparison. The bytes that a model file fixes are [counted](docs/MEMORY.md) from its directory before anything is loaded. The first [operators of the reference path](docs/OPERATORS.md) work on rows of values. The [configuration](docs/CONFIGURATION.md) of a model is read from its directory, and its [weights](docs/WEIGHTS.md) are given as views of the file. One token goes through [one block](docs/BLOCK.md) with these weights, and the first block of the pinned file agrees with another engine. The [tokenizer](docs/TOKENIZER.md) of the file gives the tokens of a text. The tokens of a text go through [every block](docs/SESSION.md) in a cache whose row the caller lends, and on the pinned file the scores of 12 tokens agree with that other engine. A [conversation](docs/TEXT.md) is written as the template of the file writes it, and its tokens go through the model up to the text of an answer that the reference run recorded. [Greedy generation](docs/GENERATION.md) now connects these steps. Device validation and mobile measurements remain open.

## Edge experiments

[LaTeX report and PDF build](research/edge/paper/) · [French Markdown edition](research/edge/RESULTS.fr.md)
· [reproduction and data](research/edge/README.md)
· [papers and pinned sources](research/edge/SOURCES.md)

The isolated Rust lab benchmarks packed Q1_0 projections on hosted ARM64,
x86-64 and desktop Chrome/WASM. A separate Python simulation compares cache
precision on pinned Bonsai weights. These experiments leave the library
unchanged. Device throughput, energy and the ARM generation milestone remain open.

## Quick start (Rust 1.81+)

For local generation, build the release command and supply the
[pinned GGUF](docs/MODEL.md) and a UTF-8 prompt file.

```sh
cargo build --release --locked --offline -p tacosgpu-cli
target/release/tacosgpu --model /path/Bonsai-1.7B-Q1_0.gguf \
  --context 512 --max-new-tokens 128 < prompt.txt
```

The [CLI guide](docs/CLI.md) covers setup, chat, token tracing and the two
reference continuations.

Install Rust through official rustup, then from the repository root:

```sh
cargo test --workspace --locked --offline
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 binary
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 ternary
cargo run --release --locked --offline -p tacosgpu-core --example gguf_directory -- model.gguf
```

The last command prints the directory of a GGUF file you already have, reading only its start. The benchmark takes rows (≤4096), columns (≤8192), iterations (≤1000), format. It runs both int8 implementations on identical weights, checks equal outputs, alternates measurement order, and reports the median and component bytes in JSON. It measures **synthetic GEMV**, not tokens/s. Record the machine and compare release builds on actual ARM hardware. Neither speedup nor joules/token is established.

Example of the public scalar API:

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

The core itself never allocates a GEMV output or scratch buffer.

## Agent workflow

- [TODO](TODO.md) — priorities, executable tasks and completion evidence.
- [Agent changelog](CHANGELOG.md) — changes, decisions, validation, blockers and next action.
- [Agent entry point](AGENTS.md) and [context map](CONTEXT.md) — task-specific routing.
- [ICM](icm/CONTEXT.md) — four sequential gates and [active work](icm/active.md).
- [Contributing](CONTRIBUTING.md) — branch names, correction cycle, engineering rules and file layout.

## Requirements & verification

- [PO](docs/PO.md) — scope, model roadmap, metrics, design, 20 user stories, sprints and references.
- [BDD matrix](docs/BDD.md) — expected results, scenario status and methodology.
- [Internal format](docs/FORMAT.md) — layouts, numerical contract and validation.
- [GGUF reader](docs/GGUF.md) — accepted subset, limits, bounded work and errors.
- [Pinned model](docs/MODEL.md) — files, fingerprints, reference reader and what G01 checks.
- [Reference run](docs/REFERENCE.md) — tokens and logits that llama.cpp computes on the pinned model, tolerance and limits.
- [Reference operators](docs/OPERATORS.md) — definitions, distances to exact arithmetic, refusals and limits.
- [Embedding lookup and rotary positions](docs/POSITIONS.md) — the same, for the rows of tokens and the rotation of queries and keys.
- [Grouped-query attention](docs/ATTENTION.md) — the same, for what one token takes from the tokens that it sees.
- [Configuration of a model](docs/CONFIGURATION.md) — the keys and the tensors that are read in a model file, every refusal and its order.
- [Weights of a model](docs/WEIGHTS.md) — the views of the tables and of the gains of a model file, what is checked at reading, every refusal and its order.
- [One token through one block](docs/BLOCK.md) — the product of a table by a row, the steps of a block, the rows of the caller, the scores of the output, and the first block of the pinned file against another engine.
- [Tokenizer](docs/TOKENIZER.md) — the keys that are read, the three ways to read markers, the cut into pieces and its two tables, the merges, every refusal, where each expected token comes from, and what was measured.
- [The tokens of a text through every block](docs/SESSION.md) — the row of a cache for a context, one call per token, a full cache, every refusal and its order, what a text of the pinned model needs in bytes, and the scores of the pinned file against another engine.
- [A text through the model](docs/TEXT.md) — the chat template that is recognised, what it writes, the three ways to read a conversation, a marker that a person typed, the rows, a text joined from its parts, a text out of tokens, every refusal and its order, where each expected token comes from, and a conversation on the pinned file up to the text of its answer.
- [Development notes](docs/DEVELOPMENT.md) — milestones, command list and known limits.
- [Quantization scenarios](features/quantization.feature), [GGUF](features/gguf.feature), [memory](features/memory.feature), [operators](features/operators.feature), [positions](features/positions.feature), [attention](features/attention.feature), [configuration](features/configuration.feature), [weights](features/weights.feature), [block](features/block.feature), [tokenizer](features/tokenizer.feature), [session](features/session.feature), [text](features/text.feature), [roadmap](features/roadmap.feature).
- [Baseline CI run 51383659847](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847) passed Rust tests, release builds and benchmark smoke tests on Linux x86-64 and ARM64 at commit `5c45f09`. The separate wasm32 job passed compilation only. Phone and browser measurements remain pending.

## First milestones

1. Connect the Q1_0 view to a bounded GGUF directory parser (implemented; tested on x86-64, ARM64 and WASM32 under WASI).
2. Pin the model (done), record reference tokens and logits (done), and measure reproducible baseline on real ARM and in a browser.
3. Implement reference Qwen3 dense operators (the four that act on one row of values, the embedding lookup, the rotary positions and the attention are done, their figures are read in the model file, a block puts them together for one token, the tokenizer gives the tokens of a text, and the tokens go through every block in a bounded cache; text input and greedy generation have their own tests) and actual model golden logits.
4. Benchmark NEON against scalar/popcount; preserve fallbacks.
5. WASM SIMD, browser worker, then WebGPU.

Do not upload model weights or personal prompts. No runtime network access in the core. An open-source license is still pending owner approval.
