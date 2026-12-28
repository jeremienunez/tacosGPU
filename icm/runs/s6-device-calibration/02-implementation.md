# Per-worker calibration and selection

[The decision rule](../../../research/prefill/calibrate.mjs) receives
a timing callback and has no access to the adapter name or model input.
Four warm-up submissions precede four order-balanced pairs per length.
A suffix of convincing wins selects a switch. Invalid measurements
and expired budgets discard partial choices. Additional late probes
at 505 and 497 can narrow a winning final stripe.

[The integration](../../../research/prefill/calibration.mjs) prepares
the optional alternate first pass on hardware. After verified model
upload and before any request, initialize synthetic queries and one
layer of K/V. Time equal-sized repetitions using the worker clock
around submission and queue completion. Reuse scratch, reset after
probes, never request timestamps and never persist profiles. Device
errors propagate. The regular builds keep the same files.

[Decision tests](../../../research/prefill/tests/calibrate.mjs) cover
noise, minimum effect, ties, budget, warm-up, bounds and injected clock
values. [Worker tests](../../../research/prefill/tests/device.mjs)
exercise the built graph, grid, cleanup, fallback, device loss and
reuse. Run `node --test research/prefill/tests/calibrate.mjs research/prefill/tests/device.mjs`
after `scripts/build_web.sh`. Local demo exports include calibration
timing, threshold, reason and the number of lengths tested.

For the comparison, use [the two worker harness](../../../web/gpu/tests/comparison.mjs)
with the pinned external BitGPU build, 128 and 384 input tokens and
128 outputs. Use the same input IDs and verify their native digests.
Android follows the [USB protocol](../s6-adreno/02-implementation.md)
with the four-lane profile, temperature checks and cooldowns. No model
transfer or setup in the request timer. Keep the stripe-only experiment
at `4dbd561` separate from the refined selector.
