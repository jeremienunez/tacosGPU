#!/bin/sh
# Build the bounded projection bridge without a browser package manager.
set -eu
cd "$(dirname "$0")/.."
dest=${1:-artifacts/gpu}
target=wasm32-unknown-unknown
mkdir -p "$dest"
cargo build --offline --locked --release --target "$target" -p tacosgpu-gpu --features projection
cp "${CARGO_TARGET_DIR:-target}/$target/release/tacosgpu_gpu.wasm" "$dest/projection.wasm"
cp web/gpu/index.mjs web/gpu/index.d.mts web/gpu/device.mjs web/gpu/q1.wgsl "$dest/"
cp LICENSE THIRD_PARTY_NOTICES "$dest/"
