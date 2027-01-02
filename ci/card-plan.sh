#!/usr/bin/env bash
# What a graphics card is asked, without a card: the projection module, its test under Node and
# the tests of the crate as a WASM program. Needs the targets wasm32-unknown-unknown and wasm32-wasip1.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_WASM32_WASIP1_RUNNER="${CARGO_TARGET_WASM32_WASIP1_RUNNER:-node --no-incremental-marking $PWD/scripts/wasi_runner.mjs}"
scripts/build_gpu.sh
node web/gpu/tests/module.mjs
cargo test --locked --offline -p tacosgpu-gpu --target wasm32-wasip1
