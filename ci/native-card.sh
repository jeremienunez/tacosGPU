#!/usr/bin/env bash
# The program of a graphics card, outside the workspace: its form, its lints, the tests of its
# library, and a build with the oldest Rust that it declares. The tests of its library ask for no
# card and run. The others are compiled and none runs: they ask for one.
set -euo pipefail
cd "$(dirname "$0")/.."
cd crates/tacosgpu-native
cargo fetch --locked
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --lib --locked --offline
version="$(sed -n 's/^rust-version = "\([0-9][0-9.]*\)"$/\1/p' Cargo.toml)"
test -n "$version"
rustup toolchain list | grep -q "^$version-" || rustup toolchain install "$version" --profile minimal
cargo "+$version" build --locked --offline
