# GPU variants · implementation

[Variant selection](../../../research/prefill/variants.mjs) changes only
the two passes of split single-position attention. The flags require
`SPLIT=1`. Rebuilding with no flags reproduces both original worker
trees. The prefill panels, standard graph and F32 remain unchanged.

- [Fused packing](../../../research/prefill/pack.wgsl) writes 128
  combined values into shared storage. Thirty-two invocations quantize
  four components each. Eight transpose the planes directly into
  the existing output row, eliminating one launch in each layer.
- [Shared KV](../../../research/prefill/shared.wgsl) handles a pair of
  query heads per stripe, with a vector of two scores, maxima and
  denominators. Each subgroup of four lanes per key reads K once.
  Each V component is multiplied by both weights. Output uses the
  original 130-float records. The grid issues exactly ceil(length/32)
  stripes and skips unused keys.
- [Plan checks](../../../research/prefill/tests/plan.mjs) cover flags,
  profiles, dispatch shapes and counts. [Packing](../../../research/prefill/tests/packing.mjs)
  and [attention](../../../research/prefill/tests/attention.mjs) check
  equivalent packed words and F64 results on physical GPU adapters.
- Run the [lab build](../../../research/prefill/README.md) with
  `FUSE_PACK` and `SHARE_KV` at 0 or 1. Run
  `node --test research/prefill/tests/plan.mjs`, compare each against
  the [BitGPU reference](../../../web/gpu/tests/comparison.mjs), then
  `COMPARE_PHASE=decode node research/prefill/compare.mjs` for direct
  rotating controls. Use the [phone protocol](../s6-adreno/02-implementation.md)
  with the four-lane profile. Require digests and enabled hardware.
