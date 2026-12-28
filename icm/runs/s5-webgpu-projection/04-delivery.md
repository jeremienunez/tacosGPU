# TG-011 · A first projection ready for review

Branch `feature/tg-011-webgpu` starts at the
[#42 merge](https://github.com/jeremienunez/tacosGPU/pull/42) on main.
The [guide](../../../docs/WEBGPU.md) documents configuration, numerical
limits, role of the caller and reproduction. The [checks](03-validation.md)
cover the planner, WGSL and scalar replay for one matrix.

## Publication

[PR #43](https://github.com/jeremienunez/tacosGPU/pull/43) merged as
`8f09fe5` after the [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52162634953),
[real model](https://github.com/jeremienunez/tacosGPU/actions/runs/52162635056)
and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52162635013)
checks succeeded. Integrated main into this branch in `72349a5` and
confirmed that revision on origin for [review against main](https://github.com/jeremienunez/tacosGPU/compare/main...feature/tg-011-webgpu).
The combined workspace retains the TG-010 worker, its CI jobs and W06.
These parent checks are separate from CI for the GPU branch.

- [W07](../../../features/gpu.feature) covers the Rust admission plan.
  The CI job exercises model-free Node and WASI checks.
- The [weighted TG-011 entry](../../../TODO.md) stays open. No README,
  roadmap marker, engine default, model file or third-party dependency changed.
  The projection is separate from the default WASM generation path.
  Full-model GPU dispatch is a follow-up on a separate branch.
- Each operation currently creates a device and reads each tile back.
  No throughput estimate or mobile GPU result follows from this slice.

Next, reuse a device and pipeline inside the browser worker for two
successive projections, bound resident inputs and buffers, and verify
device loss without mixing old and recomputed states. Repeat against
the pinned tensor before extending to a model block.
