#!/bin/sh
# Build the CPU modules and opt-in WebGPU variant with the same bounded linear memory and no shared state.
set -eu
cd "$(dirname "$0")/.."
dest=${1:-artifacts/web}
# A wasm32 page is 64 KiB. Limit syntax before arithmetic to avoid
# shell expression evaluation, octal input and integer overflow.
limit=${TACOSGPU_WEB_MEMORY_BYTES-536870912}
invalid_limit() {
    echo 'TACOSGPU_WEB_MEMORY_BYTES must be a positive decimal multiple of 65536 up to 4294967296' >&2
    exit 2
}
case "$limit" in ''|0*|*[!0-9]*|???????????*) invalid_limit ;; esac
[ "$limit" -le 4294967296 ] && [ "$((limit % 65536))" -eq 0 ] || invalid_limit
mkdir -p "$dest"
target=wasm32-unknown-unknown
for name in scalar simd webgpu; do
    feature=-simd128
    if [ "$name" = simd ]; then feature=+simd128; fi
    set --
    if [ "$name" = webgpu ]; then set -- --features webgpu; fi
    RUSTFLAGS="-C target-feature=$feature -C link-arg=--max-memory=$limit -C strip=symbols" \
      cargo build --offline --locked --release --target "$target" -p tacosgpu-web "$@"
    cp "${CARGO_TARGET_DIR:-target}/$target/release/tacosgpu_web.wasm" "$dest/$name.wasm"
done
cp web/index.mjs web/index.d.mts web/worker.mjs "$dest/"
mkdir -p "$dest/gpu"
cp web/gpu/device.mjs web/gpu/graph.mjs web/gpu/tables.mjs web/gpu/state.wgsl web/gpu/products.wgsl web/gpu/generation.mjs "$dest/gpu/"
cp LICENSE THIRD_PARTY_NOTICES "$dest/"
