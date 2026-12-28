# TG-012 · Fused packing and query pairs

Build two independent opt-in INT8 variants on the [OnePlus branch](../s6-adreno/04-delivery.md)
at `33fa323`, following [US-12](../../../docs/PO.md) and
[W03](../../../features/roadmap.feature). Keep the standard worker,
F32, the experimental default, 512-position limit, 360,846,312-byte
GPU budget and the two [native fixtures](../../../web/gpu/tests/workload.mjs).

- Fuse post-attention packing with the stripe reduction. Preserve
  INT8 planes, signs, scales and totals. Avoid a separate quantize pass.
- Have adjacent query heads read common K/V in one workgroup. Keep
  independent scores, causal limits and output slots for each head.
- Check shader and graph behavior before performance claims. Verify
  the two separate variants and their combination. Test the actual
  OnePlus, RTX and Intel hardware against the pinned BitGPU module in
  the same browser with greedy 128-token requests. Require native
  output agreement, include regressions and keep thermal limits.
  Record per-trial measurements with initial calls, warm-ups and five
  measured pairs for each reported comparison. No release gate or speed
  guarantee. No external publication of unvalidated kernels.
