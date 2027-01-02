#!/usr/bin/env bash
# The oldest Rust that the workspace declares must still build and pass the tests. Install it
# first: rustup toolchain install <rust-version of Cargo.toml> --profile minimal
set -euo pipefail
cd "$(dirname "$0")/.."
version=${MINIMUM_RUST:-$(sed -n 's/^rust-version = "\([0-9][0-9.]*\)"$/\1/p' Cargo.toml)}
test -n "$version"
cargo "+$version" --version
cargo "+$version" test --workspace --locked --offline
cargo "+$version" test --locked --offline -p tacosgpu-core --features tiny-character-table
