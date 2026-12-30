# TG-013 · Streaming PTQ1_0 import and mobile admission

Start from [the mobile backlog](../s6-scale-evaluation/04-delivery.md)
at `67e9164`. Address the hybrid prerequisite for
[H01](../../../features/roadmap.feature) and [US-12](../../../docs/PO.md).
H01 specifically requires 2B state comparisons. Keep it planned.
This slice is an experimental import path and evaluation harness.

- Pin 4B, 9B and 2.5 27B PTQ1_0 files, verify bytes and digests.
  Reject unrecognized shapes, bad ranges, oversized buffers or inadequate
  available memory before transfer. Account for the expanded GPU format,
  KV and linear state separately from on-disk bytes. No full-size copy
  of the model on the phone during transfer.
- Convert 28-byte PTQ1_0 blocks to signed bit planes and FP16 scales in
  a bounded Rust/WASM tile. Check all trit positions, arbitrary stream
  boundaries, invalid sizes and real tensor bytes independently. Keep the
  standard Q1_0 engine and public API unchanged. Use the existing pinned
  BitGPU reference for hybrid scheduling and GPU computation. Identify
  the loader and the inference engine separately in all measurements.
- Run a short, controlled 4B session before 9B on a physical OnePlus
  if connected and admitted. Retain refusal and thermal evidence. Do
  not force 27B onto a phone with insufficient available memory. Exercise
  the same local harness on the desktop and compare with a named native
  reference. Verify transferred bytes and local tokenization. No phone
  claim from PC measurements or forecasts.
- Include anonymized public dialogue history and held-out exact-answer
  tasks. Report output count, stops, correctness and speed separately.
  Keep all weights and raw text outside the repository. No release,
  endurance, MoE or standalone TacosGPU hybrid-generation claim.
