# TacosGPU

**Rust-first edge inference engine — experimental core, pre-MVP.**

Mission: run compact language models on ARM CPUs, phones and browsers, with bounded memory and evidence-based improvements in sustained throughput and energy. CUDA and server throughput are not the first milestone.

## Status

| Component | State |
|---|---|
| Product and engineering specification | Written |
| Dependency-free, no_std Rust core | Source implemented; compilation not yet verified |
| Synthetic binary and ternary GEMV, scalar F32 and int8 reference | Implemented; Rust tests pending |
| Portable int8 bit-plane/popcount kernel | Implemented; Rust tests and performance validation pending |
| Memory component ledger | Implemented; Rust tests pending |
| Gherkin requirements and linked tests | 13 mapped, 14 planned; Rust runner not executed yet |
| Independent mathematical oracle and BDD registry check | Executed in Python |
| GGUF / real Bonsai generation | Planned (not supported yet) |
| ARM NEON / WASM SIMD / WebGPU / Android / iOS | Planned |

The two internal formats are **not GGUF Q1_0, PQ2_0 or BitNet layouts**. They are experimental packed matrices for isolated kernel development. This project does not currently generate language-model tokens or have validated mobile benchmarks.

## Quick start (Rust 1.81+)

Install Rust through official rustup, then from the repository root:

```sh
cargo test --workspace --locked --offline
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 binary
cargo run --release --locked --offline -p tacosgpu-bench -- 512 2048 20 ternary
```

The benchmark takes rows (≤4096), columns (≤8192), iterations (≤1000), format. It runs both int8 implementations on identical weights, checks equal outputs, alternates measurement order, and reports the median and component bytes in JSON. It measures **synthetic GEMV**, not tokens/s. Record the machine and compare release builds on actual ARM hardware. Neither speedup nor joules/token is established.

Example of the public scalar API:

```rust
use tacosgpu_core::{Format, PackedMatrix};
let bytes = [0x15, 0x0a];
let matrix = PackedMatrix::new(Format::Binary, 2, 5, &bytes, &[0.5, 2.0])?;
let mut output = [0.0; 2];
matrix.gemv_f32(&[1., 2., -3., 4., 0.5], &mut output)?;
assert_eq!(output, [-3.75, 15.0]);
# Ok::<(), tacosgpu_core::Error>(())
```

In a standalone app, return Result<(), tacosgpu_core::Error> from the enclosing function. The core itself never allocates a GEMV output or scratch buffer.

## Requirements & verification

- [PO](docs/PO.md) — scope, model roadmap, metrics, design, 20 user stories, sprints and references.
- [BDD matrix](docs/BDD.md) — expected results, scenario status and methodology.
- [Internal format](docs/FORMAT.md) — layouts, numerical contract and validation.
- [Development notes](docs/DEVELOPMENT.md) — milestones, command list and known limits.
- [Quantization scenarios](features/quantization.feature), [memory](features/memory.feature), [roadmap](features/roadmap.feature).
- CI: test on hosted Linux, cross-compile check on ARM64 and WASM. Cross-checking is not native execution.

## First milestones

1. Confirm CI and run microbench on a real ARM CPU.
2. Build strict GGUF parser and exact Q1_0 format adapter.
3. Implement reference Qwen3 dense operators and actual model golden logits.
4. Benchmark NEON against scalar/popcount; preserve fallbacks.
5. WASM SIMD, browser worker, then WebGPU.

Do not upload model weights or personal prompts. No runtime network access in the core. Licensing for a future public release is pending owner approval; no open-source license is granted yet.
