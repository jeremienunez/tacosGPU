#!/usr/bin/env bash
# The tests of the engine, whose small models are built in memory, its release build and its
# short benches. The hosted job also sets CARGO_PROFILE_TEST_OPT_LEVEL=1.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --workspace --locked --offline
cargo test --locked --offline -p tacosgpu-bench --example prompt_scores
# The same tests of the core, built with the tiny table of the classes of characters.
cargo test --locked --offline -p tacosgpu-core --features tiny-character-table
cargo build --workspace --release --locked --offline
cargo run --release --locked --offline -p tacosgpu-bench -- 64 129 5 binary
cargo run --release --locked --offline -p tacosgpu-bench -- 64 129 5 ternary
# The cut of a text into pieces, measured with each table on this machine.
cargo run --release --locked --offline -p tacosgpu-bench --bin pieces
cargo run --release --locked --offline -p tacosgpu-bench --bin pieces --features tiny-character-table
