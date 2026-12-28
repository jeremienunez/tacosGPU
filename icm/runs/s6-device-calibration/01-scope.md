# TG-012 · Per-device attention threshold

Start from [adaptive selection](../s6-adaptive-attention/04-delivery.md)
at `2a90035`. Address [S6, US-12](../../../docs/PO.md) while keeping
[W03](../../../features/roadmap.feature) planned.

- Use a separate opt-in INT8 lab worker. Learn a per-device switch point
  from bounded, paired timing of the two first-pass kernels on synthetic
  data. No prompt, user text, persistent profile, optional timestamp
  extension or device name lookup as a proxy for timing. Prefer the
  original if timing is inconclusive. Keep the 512-slot, 360,846,312-byte
  buffer plan and existing fixed builds.
- Account for setup time and selected positions. Exercise deterministic
  decisions, invalid data, fallback and reuse. Check native output IDs
  before claiming performance against the pinned BitGPU reference.
- Compare on the PC (Intel and NVIDIA) and OnePlus when connected.
  Use the public inputs, F32 KV and 128 generated IDs. Keep phone trials
  short, allow cooling and stop at thermal warnings. Record missing
  hardware or incomplete comparisons honestly. No default, sustained
  performance, release or third-party publication of this lab.

## Timing refinement

The preliminary Intel runs favored shared reads at 511 but the
beginning of that stripe was inconclusive. Before final comparisons,
probe two more points inside that last stripe when the endpoints
disagree. Keep the same conservative win criteria and 400 ms
inter-batch deadline. Preserve screening results separately.
