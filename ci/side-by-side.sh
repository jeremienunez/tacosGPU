#!/usr/bin/env bash
# Runs the commands given on its input, one on each line, as many at once as the machine has
# processors. CHECKS_AT_ONCE asks for another count. None may need what another one leaves.
# Each says its time and its words when it ends. All of them run, then this fails if one did.
set -euo pipefail
one() {
  local start=$SECONDS said code=0 verdict=passed
  said=$(bash -c "$1" 2>&1) || code=$?
  [ "$code" -eq 0 ] || verdict="FAILED with $code"
  printf '== %s: %s in %s s\n%s\n' "$1" "$verdict" "$((SECONDS - start))" "$said"
  [ "$code" -eq 0 ]
}
export -f one
xargs -P "${CHECKS_AT_ONCE:-$(nproc)}" -d '\n' -I{} bash -c 'one "$1"' _ {} || {
  echo "Look for FAILED above." >&2
  exit 1
}
