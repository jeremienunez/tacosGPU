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
