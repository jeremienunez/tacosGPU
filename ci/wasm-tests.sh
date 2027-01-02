#!/usr/bin/env bash
# The tests of the core and of the web crate as WASM programs under Node, with a 32-bit `usize`.
# Needs the target wasm32-wasip1.
set -euo pipefail
cd "$(dirname "$0")/.."
# Why Node has this option: docs/DEVELOPMENT.md.
export CARGO_TARGET_WASM32_WASIP1_RUNNER="${CARGO_TARGET_WASM32_WASIP1_RUNNER:-node --no-incremental-marking $PWD/scripts/wasi_runner.mjs}"
rustc --version && cargo --version && node --version
cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1 --features tiny-character-table
RUSTFLAGS="-C target-feature=+simd128" \
  cargo test --release --locked --offline -p tacosgpu-core --target wasm32-wasip1 --test q1_panel
cargo test --locked --offline -p tacosgpu-web --target wasm32-wasip1 \
  --test worker --test resident --test directory --test file --test refusal --test file_answers \
  --test served --test card_settings --test card_served --test answer --test admitted \
  --test account --test no_hidden_bound --test conversation
# The cut of a text into pieces, measured with each table under Node.
cargo run --release --locked --offline -p tacosgpu-bench --bin pieces --target wasm32-wasip1
cargo run --release --locked --offline -p tacosgpu-bench --bin pieces --target wasm32-wasip1 \
  --features tiny-character-table
