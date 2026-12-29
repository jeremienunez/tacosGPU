# TG-012 · Preserve four-lane addition order on Blackwell

Start at `867caae` from the [architecture experiment](../s6-architecture-policy/03-validation.md).
The [recorded logits](../../../research/prefill/profile/architecture-scores.csv)
diverged at prediction 45 on the French case independently of KV
sharing. Four decode lanes recovered the native trace but reduced
throughput. Address [US-12](../../../docs/PO.md) while keeping
[W03](../../../features/roadmap.feature) planned.

- Preserve 16 cooperating lanes per row pair in the opt-in lab INT8
  decode graph on positively identified NVIDIA Blackwell hardware.
  Group scaled contributions into the four ordered accumulators used
  by the four-lane projection. Cover widths 16 and 48 including the
  odd vocabulary tail and gate/up pairing. Keep the same dispatches,
  barriers, GPU buffer plan, prompt panels and KV choices.
- Reject incompatible settings. Leave other builds, adapters, software
  fallback, standard worker and F32 alone. No decisions based on prompts,
  token IDs, ranks or model output.
- Verify adversarial float32 arithmetic, workgroup indexing, dispatch
  shapes, routing and preserved builds before hardware trials. Compare
  the [five traces](../../../research/prefill/profile/architecture-traces.csv)
  with the native IDs, baseline and pinned BitGPU on the RTX. Measure
  paired decode and request time before claiming any throughput result.
  No general quality, sustained speed or release claim.
