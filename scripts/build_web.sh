#!/bin/sh
# Build the two modules with the same bounded linear memory and no shared state.
set -eu
cd "$(dirname "$0")/.."
dest=${1:-artifacts/web}
mkdir -p "$dest"
target=wasm32-unknown-unknown
for name in scalar simd; do
    feature=-simd128
    if [ "$name" = simd ]; then feature=+simd128; fi
    RUSTFLAGS="-C target-feature=$feature -C link-arg=--max-memory=536870912 -C strip=symbols" \
      cargo build --offline --locked --release --target "$target" -p tacosgpu-web
    cp "${CARGO_TARGET_DIR:-target}/$target/release/tacosgpu_web.wasm" "$dest/$name.wasm"
done
cp web/index.mjs web/index.d.mts web/worker.mjs "$dest/"
