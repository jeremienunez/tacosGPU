# Fixed builds and paired validation

The [existing variant](../../../research/prefill/variants.mjs) swaps
16 single-head workgroups for 8 groups with two query heads in decoded
positions. It leaves prefill and the second pass unchanged. Set
`SHARE_KV=0` for the control and `SHARE_KV=1` for fixed sharing.
Use the default desktop profile and `PREFILL_PROFILE=four` on
the OnePlus. Keep fusion disabled, split attention enabled and span 16.
Verify both graph shapes and the hashes of all eleven served worker
files per build. Use the same [BitGPU settings](../../../web/gpu/tests/reference-worker.mjs)
and [public workloads](../../../web/gpu/tests/workload.mjs) on both.

The [reducer](../../../research/prefill/profile/sharing.mjs) rejects
partial rotations, changed positions, wrong native ID digests, missing
or mixed sessions and impossible clocks. It pairs each candidate
with each control in its own round. Keep per-session medians separate
from the median of relative changes. The [tests](../../../research/prefill/tests/sharing.mjs)
exercise both signs, strict win counts, ties, complete rotations and
negative cases. Run `node --test research/prefill/tests/sharing.mjs`.

The local harness uses Chrome and three dedicated workers with the
same model file. On desktop Playwright takes the browser offline after
loading. On Android Chrome returns measurements to the local USB server
after each timed request. The screen must stay visible. A preliminary
trial stopped after six warm-up generations when the GPU sensor
crossed the stop limit. The new mobile protocol requires cooling before
every generation and retains all initial and failed trials separately.
The ordered list of timed requests is unchanged.
