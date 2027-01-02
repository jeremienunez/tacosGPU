#!/usr/bin/env bash
# Formatting and lints. All of them always run, so one run shows every failure.
set -euo pipefail
cd "$(dirname "$0")/.."
rustc --version && cargo --version && cargo fmt --version && cargo clippy --version
failed=0
cargo fmt --all --check || failed=1
cargo clippy --workspace --all-targets --locked --offline -- -D warnings || failed=1
cargo clippy --locked --offline -p tacosgpu-core -p tacosgpu-bench --all-targets \
  --features tacosgpu-core/tiny-character-table,tacosgpu-bench/tiny-character-table -- -D warnings || failed=1
exit "$failed"
