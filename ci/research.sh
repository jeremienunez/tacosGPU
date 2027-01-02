#!/usr/bin/env bash
# The tests of research/ that need no model, no network and no package.
set -euo pipefail
cd "$(dirname "$0")/.."
node --test research/prefill/tests/plan.mjs research/prefill/tests/profile.mjs \
  research/prefill/tests/adaptive.mjs research/prefill/tests/calibrate.mjs \
  research/prefill/tests/device.mjs research/prefill/tests/impact.mjs \
  research/prefill/tests/sharing.mjs research/prefill/tests/architecture.mjs \
  research/prefill/tests/rtx.mjs
node research/prefill/profile/sharing.mjs > "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/kv-summary.json"
research/hybrid/check.sh
