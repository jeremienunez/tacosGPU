# Development

## Milestone 0 — decision log

- Name selected by PO: TacosGPU. The public repository is jeremienunez/tacosGPU. The project license remains undecided.
- Rust 1.81+, edition 2021, no runtime dependency for core, no unsafe in initial slice.
- Internal weight formats intentionally separate from model file formats. Next adapter will follow pinned upstream GGUF and Q1_0 references.
- Portable bit-plane algorithm is a candidate, not an optimized backend. Arm NEON and WASM SIMD variants require hardware benchmarks and feature detection.
- Do not prematurely build a general tensor framework. Prioritize a correct vertical model slice.

## Commands

```sh
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo fmt --all
cargo clippy --workspace --all-targets
rustup target add aarch64-unknown-linux-gnu wasm32-unknown-unknown
cargo check -p tacosgpu-core --target aarch64-unknown-linux-gnu
cargo check -p tacosgpu-core --target wasm32-unknown-unknown
```

Rust checks, fmt and clippy need an installed Rust toolchain. The Linux jobs exercise ARM64 and x86-64. The WASM job checks compilation only. Mobile operation requires device tests. Do not put Rust tests in green status until the actual cargo suite passes. Resolve formatting and lint as part of the first real Rust run.

## Next issues (ordered)

1. Execute CI; fix compile/lint/format issues if any.
2. Establish baseline on real ARM and BitGPU in a browser using identical Bonsai model files.
3. GGUF parser bounds testing + Q1_0 adapter; pin and verify reference upstream format.
4. Implement embedding, RMSNorm, RoPE, GQA and SwiGLU with numerical fixtures.
5. Serialize model architecture, validate F32 dense generation against golden logits.
6. Implement NEON microkernels and measure whether prepacking/bit planes pay.
7. Implement WASM SIMD, worker, then WGSL. No NPU claim before testing.

Use features/roadmap.feature and docs/PO.md as requirements. Any PR claiming performance must include reproducible raw results and make limitations clear.
