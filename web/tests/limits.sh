#!/bin/sh
# Reject malformed overrides before Cargo. A small valid limit compiles,
# then the Rust allocator must decline the model without trapping.
set -eu
cd "$(dirname "$0")/../.."
dest=${1:-artifacts/web-small}
for limit in '' 0 -65536 01000000 65537 4295032832 65536x 10000000000; do
    code=0
    TACOSGPU_WEB_MEMORY_BYTES="$limit" scripts/build_web.sh "$dest" 2>/dev/null || code=$?
    test "$code" -eq 2
done
export TACOSGPU_WEB_MEMORY_BYTES=134217728
scripts/build_web.sh "$dest"
node web/tests/module.mjs "$dest"
