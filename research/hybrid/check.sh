#!/bin/sh
# No network, model, build system or third-party module required.
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustfmt --edition 2021 --check ptq.rs
rustc --edition 2021 --test ptq.rs -o "$tmp/ptq-tests"
"$tmp/ptq-tests"
rustc --target wasm32-unknown-unknown --edition 2021 -O --crate-type cdylib \
  -C panic=abort -C strip=symbols ptq.rs -o "$tmp/ptq.wasm"
for script in ./*.mjs; do node --check "$script"; done
PTQ_WASM="$tmp/ptq.wasm" node --test tests.mjs
node --check bench/page.mjs
python3 bench/tests.py
for script in engine/*.mjs engine/pc.cjs; do node --check "$script"; done
(cd engine && sha256sum --check --quiet origin.sha256)
python3 engine/tests.py
