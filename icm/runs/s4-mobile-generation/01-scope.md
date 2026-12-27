# TG-010 · Chrome Android generation

Mobile follow-up to the [worker](../s4-wasm-worker/04-delivery.md), requested
against the 2.656 tok/s [native reference](../s3-arm-default/03-validation.md).
Use the same OnePlus, Android version, USB power, pinned GGUF, 512 slots,
greedy sampling, F32 activations and KV, and the 15-token public
`even-numbers` input in [prompts.json](../../../fixtures/bonsai-1.7b/prompts.json).
Measure a complete 128-token response with one dedicated SIMD128 worker.

- Verify the live SIMD selection, the foreground page, the output limit,
  all 128 IDs and the UTF-8 output against the native capture. The
  [upstream fixture](../../../fixtures/bonsai-1.7b/reference_outputs.tsv)
  covers the first eight choices only.
- Follow the [PO](../../../docs/PO.md) repetition and timing rules. Retain
  the first run, warm-ups and timed trials separately. Report latencies,
  dispersion and thermal observations. Preserve interrupted attempts.
- Browser clocks include delivery to the page. Native used four threads on
  CPUs 4–7, a 4 GB virtual address limit and fresh processes. Report a
  system comparison, with no causal attribution to SIMD or the browser.

This is a measurement of existing code at `dd30a2d`. No engine change or
new BDD claim. [W06](../../../features/worker.feature) bounds requests.
W01, W04, W05, WebGPU, cancellation, energy, RSS and endurance are outside
this throughput test. Preserve the README and tracked backlog markers.
