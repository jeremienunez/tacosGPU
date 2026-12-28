# Experimental WebGPU paths

- The [builder](../../../research/prefill/build.mjs) creates a separate
  worker. It shares the SDK, WASM and weights with the hosted version.
  [Prompt specialization](../../../research/prefill/prompt.mjs) reuses the
  verified operator source. [Panels](../../../research/prefill/panels.wgsl)
  read a weight block once for up to four known positions, grouped into
  16-position chunks. Only the valid tail writes. A dispatch boundary
  makes all rotations visible before causal attention. The final prompt
  position always uses the usual scoring path.
- [Stripes](../../../research/prefill/stripes.wgsl) produce partial
  attention for 32 visible positions at a time and merge using a shared
  maximum. They reuse vocabulary storage before the head. [Graph](../../../research/prefill/graph.mjs)
  uses exact grids for non-vocabulary products. No additional device
  buffers or optional WebGPU features. F32 bypasses the experiment.
- [The regression](../../../web/gpu/tests/module.mjs) at `81b1c56`
  revealed 8,192 versus 6,144 pairs. `f4724f4` corrected the standard
  shape. The lab [plan test](../../../research/prefill/tests/plan.mjs)
  requires complete output pairs and valid tail dispatches.
- [Browser checks](../../../web/gpu/tests/generation.mjs) with
  `PREFILL_LAB=1 LONG=1` add [context tails](../../../research/prefill/tests/context.mjs)
  and [F64 attention replay](../../../research/prefill/tests/attention.mjs).
  The [controlled trials](../../../research/prefill/compare.mjs) rotate
  the four combinations. The [paired runner](../../../web/gpu/tests/comparison.mjs)
  separately compares the combined candidate with BitGPU.
- Build with `scripts/build_web.sh` and `node research/prefill/build.mjs`.
  Run `node --test research/prefill/tests/plan.mjs`, the device checks
  and the [ICM baseline](../../03_validation/CONTEXT.md).
