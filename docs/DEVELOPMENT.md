# Development

## Milestone 0 — decision log

- Name selected by PO: TacosGPU. The public repository is jeremienunez/tacosGPU. The project license remains undecided.
- Rust 1.81+, edition 2021, no runtime dependency for core, no unsafe in initial slice.
- Internal weight formats intentionally separate from model file formats. Q1Matrix handles the interleaved Q1_0 payload. File-level GGUF parsing remains separate.
- Portable bit-plane algorithm is a candidate, not an optimized backend. Arm NEON and WASM SIMD variants require hardware benchmarks and feature detection.
- Do not prematurely build a general tensor framework. Prioritize a correct vertical model slice.

## Commands

```sh
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo fmt --all
cargo clippy --workspace --all-targets
rustup target add aarch64-unknown-linux-gnu wasm32-unknown-unknown
cargo check -p tacosgpu-core --target aarch64-unknown-linux-gnu
cargo check -p tacosgpu-core --target wasm32-unknown-unknown
```

Rust checks, fmt and clippy need an installed Rust toolchain. The Linux jobs exercise ARM64 and x86-64. The WASM job checks compilation only. Mobile operation requires device tests. Do not put Rust tests in green status until the actual cargo suite passes. [Baseline CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847) passed at `5c45f09`; formatting and lint still need evidence. Follow the [ICM stage gates](../icm/CONTEXT.md) and [agent changelog](../CHANGELOG.md).

## Next issues (ordered)

1. Bounded GGUF parsing and Q1_0 payload selection, then actual model tests.
2. Pin model and reference runtime; establish baseline on real ARM and BitGPU in a browser using identical Bonsai model files.
3. Check formatting/lint and keep CI green.
4. Implement embedding, RMSNorm, RoPE, GQA and SwiGLU with numerical fixtures.
5. Serialize model architecture, validate F32 dense generation against golden logits.
6. Implement NEON microkernels and measure whether prepacking/bit planes pay.
7. Implement WASM SIMD, worker, then WGSL. No NPU claim before testing.

Use features/roadmap.feature and docs/PO.md as requirements. Any PR claiming performance must include reproducible raw results and make limitations clear.
