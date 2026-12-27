# Mobile SIMD comparison recorded

Local evidence on `feature/tg-010-wasm-worker`. The unmodified worker
at `dd30a2d` generated all 128 IDs correctly on nine foreground Chrome
requests. The five timed runs gave median decode 1.317 tok/s against
the historical native 2.656 tok/s. See the [timings](03-validation.md)
and [measurement method](02-implementation.md).

This adds evidence for TG-010 without changing the engine or completing
the offline web milestone. The [checklist](../../../TODO.md) retains
all roadmap markers. TG-009 is being reviewed separately in
[#42](https://github.com/jeremienunez/tacosGPU/pull/42).
No browser branch push, review or release is claimed.

Next, compare the same worker on the phone with the runtime network
disabled after load, including AbortSignal during prompt and output,
worker closure and a verified restart. Keep the CPU scheduling and
temperature timeline alongside any future throughput result.
