#!/usr/bin/env bash
# The web module: it compiles for the browser, builds, passes its tests under Node, refuses a
# wrong memory limit and says its sizes. Needs the target wasm32-unknown-unknown.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown --features tiny-character-table
scripts/build_web.sh
node web/tests/module.mjs
node scripts/web_size.mjs
node --test web/tests/readme-banners.mjs
web/tests/limits.sh
