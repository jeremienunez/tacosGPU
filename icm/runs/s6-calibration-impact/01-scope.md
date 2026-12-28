# TG-012 · Isolate the calibration benefit

Follow [the calibrated lab](../s6-device-calibration/04-delivery.md)
at `523128b` under [S6 and US-12](../../../docs/PO.md). The external
[W03](../../../features/roadmap.feature) comparison remains planned.

- Test one resident Intel Xe-LPG WebGPU worker per fresh Chrome launch,
  on the pinned [Bonsai Q1_0](../../../docs/MODEL.md), INT8 activations,
  F32 KV, 512 slots, 360,846,312 GPU buffer bytes. Use the existing
  [384-token workload](../../../web/gpu/tests/workload.mjs) and require
  all 128 greedy IDs to match its native digest.
- Isolate the measured threshold, original attention, fixed threshold
  481 and unconditional sharing in the same graph with the same buffers.
  Never force the calibration result. Exclude first runs and warm-up.
  Balance order and within-round predecessors over eight timed rounds,
  independently in each of three sessions. Reject missing rotations,
  output divergence, setup changes, invalid clocks and wrong shared counts.
- Measure time to first token, decode and full duration. Estimate how
  many requests would offset probe and optional pipeline time using
  within-round savings. Include fallback and unfavorable outcomes.
  No product changes, driver memory, energy, other GPU families,
  generalization to held-out inputs, release or sustained-rate claim.
