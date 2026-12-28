# TG-012 · Explain the gap on longer INT8 requests

Start from [the two desktop baselines](../s6-long-input/03-validation.md)
on `feature/tg-012-web-benchmark` at `11034ed`. Work toward
[US-12 and NFR-06](../../../docs/PO.md) on the pinned model.
[W03](../../../features/roadmap.feature) stays planned.

- Test whether sharing projections across known prompt positions helps
  first-token latency. Isolate attention and projection costs in decode.
  Keep [the existing generation path](../../../web/gpu/generation.mjs)
  as control. Keep the experiment opt-in and outside the default build.
- Maintain causal attention, F32 KV, 512 slots, a 128-token cap, bounded
  commands and explicit GPU allocation accounting. Cover tails and the
  first scored position. Reject unsupported experiment settings. Keep the
  original single-position and CPU fallback available.
- Use the [comparison inputs](../../../web/gpu/tests/workload.mjs)
  and [external reference](../../../docs/WEBGPU_GENERATION.md#desktop-checks-and-reproduction).
  Test on physical NVIDIA and Intel hardware. Compare greedy IDs against
  native digests. Require all 128 IDs for any accepted paired timing.
  Use controlled ablations for diagnosis, then three warm-ups and five
  measured pairs after an initial pair. Separate TTFT, decode and total
  duration, report regressions and keep failed trials in the record.
- Follow the ICM validation baseline. Exercise a long context boundary,
  repeated requests, interruption, budget and offline behavior. This
  is R&D, with no speed target required for an honest result. No new
  engine default, model, cloud or ARM claim, thermal or release gate.

## Scope adjustment after the shape check

The panel test exposed a 384-group projection being rounded up to 512
groups. The same issue reproduced on the existing Xe-LPG path, where
the fused gate has no valid second half beyond pair 6143. Correct the
shared dispatch geometry on this branch for both precision modes and
the experiment before accepting timings. Keep backend selection and
other defaults unchanged. Repeat all performance evidence on safe shapes.
