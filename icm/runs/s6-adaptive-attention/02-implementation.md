# Per-step selection in the lab

The [builder](../../../research/prefill/build.mjs) accepts
`SHARE_KV=auto` for the split INT8 experiment. [adaptive.mjs](../../../research/prefill/adaptive.mjs)
prepares one optional shared pipeline after the ordinary graph on
hardware Intel Xe-LPG only. A validation or asynchronous compilation
failure keeps the original GPU path and reports the failure. No extra
model buffers, optional device features or request readbacks.

The per-step decision uses the actual visible length, independently
of command batching. Each scored position in the 16th stripe uses
eight groups with two query heads, otherwise the original 16 groups
are used. Statistics count scheduled steps (including speculative
work before EOS is observed). No selector state is carried to the next
request. The loading cost of the new pipeline is reported separately.

[Plan tests](../../../research/prefill/tests/adaptive.mjs) check
the selected pipeline, all 28 layers, grid shape, reset and fallback.
The [rotating runner](../../../research/prefill/compare.mjs) cycles
both launch and measurement order between three sessions. Set
`COMPARE_PHASE=adaptive`, `INPUT_TOKENS=128` or `384` and
`SESSION=1`, `2` or `3`. One first request and three warm-ups precede
five measured calls per worker. Check exact IDs, shared-step count,
timings, setup, budget and offline behavior.

Run the [stage baseline](../../03_validation/CONTEXT.md), the lab
tests and the existing device checks with the adaptive bundle.

## Additional control for placement

A first desktop pass showed different rates even when both builds used
the original attention throughout a short request. To check for effects
from multiple workers, [same-worker.mjs](../../../research/prefill/profile/same-worker.mjs)
adds a test-only strategy override to the served graph in memory. All
three policies reuse a single model, pipelines and KV allocation. Set the
policy from Playwright before timing each independent request. Repeat
three fresh Intel sessions at 384 input tokens. This control does not
replace the measurements of unmodified builds or their setup times.

[selection.mjs](../../../research/prefill/profile/selection.mjs) validates
the independent-worker rotation before reporting per-session medians
and paired ratios. The [boundary replay](../../../research/prefill/tests/switch.mjs)
uses a test-only buffer copy after generation to compare full final
score rows and counts actual dispatches across the switch.

The opt-in offline demo also offers the 384 + 128 fixture and shows
the selected strategy, preparation duration and number of scheduled
steps using the shared path. Its worker is the same adaptive build
used by the harness. The regular page has no extra button or fields.
