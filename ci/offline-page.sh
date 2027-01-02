#!/usr/bin/env bash
# The page in one file, which opens without a server: built from artifacts/web, which
# ci/web-module.sh makes, then tested.
set -euo pipefail
cd "$(dirname "$0")/.."
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
npm run build --prefix web/standalone
npm test --prefix web/standalone
