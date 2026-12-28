# TG-012 · Opt-in adaptive decode attention

Start at `90ec084` after the [profiling study](../s6-attention-profile/03-validation.md).
Implement one experiment for [S6, US-12 and NFR-01/02](../../../docs/PO.md).
[W03](../../../features/roadmap.feature) and release gates stay open.

- Keep fixed original, fixed shared and default artifacts intact.
  In a separate INT8 lab build, select by hardware adapter and actual
  visible prefix for each scored step. Only physical Intel Xe-LPG
  may switch when entering stripe 16 (481–511 positions here).
  Preserve prompt panels, F32, the four-lane profile, unknown and
  NVIDIA behavior. Require split attention. Do not mix with unrelated
  experimental kernels. Reject incompatible settings explicitly.
- Compile at most one extra first-pass pipeline and reuse layout,
  scratch, KV and all bindings. Keep the 360,846,312-byte device
  buffer plan and 512-position admission. Expose actual branch counts
  and additional setup time. Avoid a new GPU readback in generation.
- Exercise 480/481 and a switch inside a batch, restart, fallback and
  invalid settings. Check full logits across the boundary separately
  from timing. Test both [native traces](../../../web/gpu/tests/workload.mjs)
  (128 and 384 input IDs, 128 generated) against both fixed paths in
  at least three new rotating sessions per workload on Intel and RTX.
  Keep order balanced across sessions, report setup, TTFT, decode,
  total latency and regressions. Only consider a default after a
  consistent request-latency win and broader validation.
- Run the [stage baseline](../../03_validation/CONTEXT.md). No new
  runtime dependencies, mobile workload, release or change to the
  automated README. This experiment is independent of CPU tuning.
