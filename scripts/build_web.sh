#!/bin/sh
# Build the CPU modules and the opt-in WebGPU variant, with no shared state. The memory of
# a module has no ceiling of ours: the context chosen when it is created asks for what it
# takes, up to the address space of wasm32. TACOSGPU_WEB_MEMORY_BYTES, when given, caps it.
set -eu
cd "$(dirname "$0")/.."
dest=${1:-artifacts/web}
# A wasm32 page is 64 KiB. Limit syntax before arithmetic to avoid
# shell expression evaluation, octal input and integer overflow.
invalid_limit() {
    echo 'TACOSGPU_WEB_MEMORY_BYTES must be a positive decimal multiple of 65536 up to 4294967296' >&2
    exit 2
}
cap=
if [ "${TACOSGPU_WEB_MEMORY_BYTES+given}" ]; then
    limit=$TACOSGPU_WEB_MEMORY_BYTES
    case "$limit" in ''|0*|*[!0-9]*|???????????*) invalid_limit ;; esac
    [ "$limit" -le 4294967296 ] && [ "$((limit % 65536))" -eq 0 ] || invalid_limit
    cap="-C link-arg=--max-memory=$limit"
fi
mkdir -p "$dest"
target=wasm32-unknown-unknown
for name in scalar simd webgpu; do
    feature=-simd128
    if [ "$name" = simd ]; then feature=+simd128; fi
    set --
    if [ "$name" = webgpu ]; then set -- --features webgpu; fi
    RUSTFLAGS="-C target-feature=$feature $cap -C strip=symbols" \
      cargo build --offline --locked --release --target "$target" -p tacosgpu-web "$@"
    cp "${CARGO_TARGET_DIR:-target}/$target/release/tacosgpu_web.wasm" "$dest/$name.wasm"
done
cp web/index.mjs web/index.d.mts web/worker.mjs "$dest/"
mkdir -p "$dest/gpu"
cp web/gpu/find-card.mjs web/gpu/card.mjs web/gpu/card-buffers.mjs "$dest/gpu/"
# The page loads these two alone. The others ran the 1.7B before the plan: research/prefill
# rewrites them to build its graphs, and reads them here.
cp web/gpu/device.mjs web/gpu/graph.mjs web/gpu/tables.mjs web/gpu/state.wgsl web/gpu/products.wgsl web/gpu/generation.mjs "$dest/gpu/"
cp LICENSE THIRD_PARTY_NOTICES "$dest/"
