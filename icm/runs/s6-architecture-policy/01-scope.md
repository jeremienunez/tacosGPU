# TG-012 · Static choice of KV sharing for an adapter family

Continue the [three-engine comparison](../s6-permanent-kv/04-delivery.md)
from `acdb045` for [US-12](../../../docs/PO.md). The [W03
comparison](../../../features/roadmap.feature) remains planned.

- Add an isolated INT8 [lab build](../../../research/prefill/build.mjs)
  with `SHARE_KV=architecture`. Read the WebGPU family at graph setup.
  Only hardware reporting exactly `intel/xe-lpg` or
  `qualcomm/adreno-8xx` should try the [paired first pass](../../../research/prefill/shared.wgsl)
  for every scored prediction. Keep the original kernel for prefill,
  NVIDIA Blackwell, other or missing labels, fallback adapters and
  optional pipeline failure. Neither label identifies an exact model.
- Preserve the 512-position, 360,846,312-byte plan, projection lanes,
  F32 path, prior options and default builds. Keep `PREFILL_PROFILE=four`
  separate on Android. No timing probes, persisted decision or
  production test override. Reject combinations with fused packing,
  disabled split attention or alternative synchronization.
- Check real dispatch shapes on a simulated device and expose the
  chosen mode, optional setup time and number of paired predictions.
  For hardware validation compare prompts against the pinned BitGPU
  reference on Intel, RTX and OnePlus. Keep changes in the first
  attention pass distinct from whole-engine effects. Report missing
  or divergent outputs. No sustained performance or release claim.
