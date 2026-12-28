# Lab setting and Android test protocol

[The builder](../../../research/prefill/build.mjs) accepts
`PREFILL_PROFILE=four` for the experimental INT8 path. It pins the
number of cooperating lanes per row pair to four. On this Adreno the
existing INT8 prefill already uses four, so only the single-position
projections change from 16 to four. This setting does not cap GPU
utilization. The regular worker, default lab and F32 selection remain
unchanged. [Tests](../../../research/prefill/tests/plan.mjs) check
the shader constants, grid coverage, control and invalid settings.

The local harness follows the [prior USB method](../s4-mobile-generation/02-implementation.md)
and [desktop benchmark](../../../web/gpu/tests/comparison.mjs). It uses
a random URL, loopback-only server, private ADB reverse route, local
verified GGUF and explicit WebGPU budget of 360,846,312 bytes. Chrome
requests a screen wake lock. A hidden tab or user stop interrupts
measurement. ADB samples the thermal service and MemAvailable outside
the page. Stop further trials on Android thermal warnings of level 2
or higher. Clean up the route and workers after the run.

Use [the existing fixtures](../../../web/gpu/tests/workload.mjs).
Check backend, adapter, INT8 activations, F32 KV, 512 slots, no prefix
reuse, 128 IDs, limit stop and both native hashes. Time page arrivals.
Post results over USB after timing each request. Repeat the two input
sizes with one initial pair, three warm-ups and five measured pairs,
alternating order. Keep the four-run pilot separate. USB transfer and
loading are excluded. This does not test a disconnected phone.

Rebuild with `scripts/build_web.sh`, `node research/prefill/build.mjs`,
`PREFILL_PROFILE=four node research/prefill/build.mjs artifacts/adreno`
and `node --test research/prefill/tests/plan.mjs`. Compare the generated
files with those served to the device and run the [stage baseline](../../03_validation/CONTEXT.md).
