#!/usr/bin/env bash
# The types that the web modules declare, checked by the examples that use them. The compiler
# is taken here alone: neither page needs it.
set -euo pipefail
cd "$(dirname "$0")/../.."
npm ci --prefix ci/web-types --ignore-scripts --no-audit --no-fund
ci/web-types/node_modules/.bin/tsc --strict --noEmit --target es2022 --module nodenext \
  web/tests/api.mts web/gpu/tests/api.mts
