# TG-012 · Matched 128-input desktop comparison

Follow [the single-request report](../s4-web-benchmark/04-delivery.md)
at `be119b6` with a controlled extension of the existing
[paired harness](../../../web/gpu/tests/comparison.mjs). Target
[US-12, NFR-06 and the benchmark protocol](../../../docs/PO.md).
[W03](../../../features/roadmap.feature) stays planned. Scope is
desktop functional replay and short-run comparison only.

- Keep the 15-token default. Add a named, deterministic 128-token
  public workload extending the same sequence of even numbers to 66,
  with the final comma and space. Confirm every prompt ID against the
  pinned tokenizer and derive the greedy output digest from the native
  command. Reject unsupported cases and keep the result files distinct.
- Same local GGUF, 512 slots, greedy 128-token quota, F32 KV, no prefix
  reuse. Use matching INT8 or F32 activations on each adapter. Compare
  the two workers independently of UI rendering. Check vendor, architecture,
  network isolation, output lengths and digests before reporting gains.
- Use [the previous settings](../s5-resident-decode/03-validation.md)
  with one initial pair, three warm-ups and five measured pairs per
  configuration. Report median and dispersion of decode rates alongside
  TTFT and total latency, including slower paths. Record divergences.
  No version change to BitGPU, memory peak comparison, sustained speed,
  corpus quality, cloud, mobile, deployment or release decision.
