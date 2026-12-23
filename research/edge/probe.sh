#!/usr/bin/env bash
# Explicit opt-in. The model stays in a disposable directory.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base='https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve'
rev='210a9e99f79cb184909d49595906526eb2b3dd9a'
curl --fail --location --silent --show-error --retry 2 --max-time 180 \
  --max-filesize 248302272 --proto '=https' --proto-redir '=https' \
  "$base/$rev/Bonsai-1.7B-Q1_0.gguf" -o "$tmp/model.gguf"
OPENBLAS_NUM_THREADS=3 python3 -u research/edge/model_probe.py "$tmp/model.gguf" "$@" --capture "$tmp/trace"
rustc -V
rustc --edition 2021 -O --crate-type rlib --crate-name tacosgpu_core \
  crates/tacosgpu-core/src/lib.rs -o "$tmp/libtacosgpu_core.rlib"
rustc --edition 2021 -O --extern "tacosgpu_core=$tmp/libtacosgpu_core.rlib" \
  research/edge/replay.rs -o "$tmp/replay"
"$tmp/replay" "$tmp/model.gguf" "$tmp/trace"
