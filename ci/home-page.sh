#!/usr/bin/env bash
# The home page, built and tested under Node. Needs the target wasm32-unknown-unknown.
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
