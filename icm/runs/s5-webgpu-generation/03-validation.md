# First generation path at 7c6c595

The implementation at `49b0366` passed the host and browser checks with
Rust 1.100.1, Chrome 159 on Linux, headful Vulkan on NVIDIA Blackwell.
The checked device was a GeForce RTX 5070 Ti Laptop GPU. The local
generation harness required a physical adapter and counted actual
dispatch calls. See [reproduction](../../../docs/WEBGPU_GENERATION.md).

The one-token prompt returned ID 25. The 15-token prompt returned
128 IDs matching the [native replay](../../../crates/tacosgpu-cli/src/engine/pinned.rs),
including the omission of 58. There were 28,028 block projections, 128
heads, 28,412 dispatches and 28,156 readbacks. No second upload of
the 197 resident tables. Chrome also passed abort, budget fallback and
induced device loss. The isolated response took 69.42 s with 2.069
decode tok/s. A separate trace spent 95.3% of decode waiting for mapAsync,
including GPU execution. No general speed or accuracy claim.

The [standard gates](../../03_validation/CONTEXT.md), Node module tests,
WASI, MSRV and pinned worker tests passed. At `41b037e`, core change
`eae0698`, the complete Git archive ran on physical OnePlus ARM64 via
NDK r29 and Rust 1.93.1. Core 109 passed, 11 ignored. W06 and W08 passed.
The initial incomplete archive lacked docs/MODEL.md and failed compilation.
The phone did not run WebGPU. Desktop measurements only.
