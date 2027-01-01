#!/usr/bin/env bash
# The program of a graphics card, outside the workspace: its form, its lints, and a build with the
# oldest Rust that it declares. Its tests are compiled and none runs: they ask for a card.
set -euo pipefail
cd "$(dirname "$0")/../crates/tacosgpu-native"
cargo fetch --locked
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
version="$(sed -n 's/^rust-version = "\([0-9][0-9.]*\)"$/\1/p' Cargo.toml)"
test -n "$version"
rustup toolchain list | grep -q "^$version-" || rustup toolchain install "$version" --profile minimal
cargo "+$version" build --locked --offline
