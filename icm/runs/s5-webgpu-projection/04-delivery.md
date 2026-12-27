# TG-011 · A first projection ready for review

Local branch `feature/tg-011-webgpu` starts at the
[#42 merge](https://github.com/jeremienunez/tacosGPU/pull/42) on main.
The [guide](../../../docs/WEBGPU.md) documents configuration, numerical
limits, role of the caller and reproduction. The [checks](03-validation.md)
cover the planner, WGSL and scalar replay for one matrix. The branch has
no push, PR or remote CI result yet.

- [W07](../../../features/gpu.feature) covers the Rust admission plan.
  The CI job exercises model-free Node and WASI checks.
- The [weighted TG-011 entry](../../../TODO.md) stays open. No README,
  roadmap marker, engine default, model file or third-party dependency changed.
  The separate TG-010 branch still needs integration before WebGPU can
  serve model requests.
- Each operation currently creates a device and reads each tile back.
  No throughput estimate or mobile GPU result follows from this slice.

Next, reuse a device and pipeline inside the browser worker for two
successive projections, bound resident inputs and buffers, and verify
device loss without mixing old and recomputed states. Repeat against
the pinned tensor before extending to a model block.
