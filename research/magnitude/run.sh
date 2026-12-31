#!/usr/bin/env bash
# Run from the repository root. No change to the runtime or to the Cargo workspace.
# Arguments, all optional: megabytes of the cold matrix, timed rounds, teams of threads.
#   bash research/magnitude/run.sh 288 5 1,8,24
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
flags=(--edition 2021 -C opt-level=3 -C codegen-units=1 -C panic=abort -C target-cpu=native)
rustc -Vv >&2
rustc "${flags[@]}" --crate-type rlib --crate-name tacosgpu_core \
  crates/tacosgpu-core/src/lib.rs -o "$tmp/libtacosgpu_core.rlib"
rustc "${flags[@]}" --extern "tacosgpu_core=$tmp/libtacosgpu_core.rlib" -C lto=fat \
  -A dead_code research/magnitude/floors.rs -o "$tmp/floors"
"$tmp/floors" "$@"
