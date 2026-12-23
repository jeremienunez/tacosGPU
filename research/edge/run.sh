#!/usr/bin/env bash
# Run from the repository root. No changes to the runtime or Cargo workspace.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
flags=(--edition 2021 -C opt-level=3 -C codegen-units=1 -C panic=abort)
case "${1:-native}" in
  native) flags+=(-C target-cpu=native) ;;
  chrome) flags+=(--target wasm32-unknown-unknown -C target-feature=+simd128) ;;
  *) echo "Use native or chrome" >&2; exit 2 ;;
esac
rustc -Vv
rustc "${flags[@]}" --crate-type rlib --crate-name tacosgpu_core \
  crates/tacosgpu-core/src/lib.rs -o "$tmp/libtacosgpu_core.rlib"
flags+=(--extern "tacosgpu_core=$tmp/libtacosgpu_core.rlib" -C lto=fat)
if [[ ${1:-native} == chrome ]]; then
  google-chrome --version
  rustc "${flags[@]}" --crate-type cdylib research/edge/lab.rs -o "$tmp/lab.wasm"
  python3 research/edge/chrome.py "$tmp/lab.wasm"
else
  rustc "${flags[@]}" research/edge/lab.rs -o "$tmp/lab"
  "$tmp/lab"
fi
