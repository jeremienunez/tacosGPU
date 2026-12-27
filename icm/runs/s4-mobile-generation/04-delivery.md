# Mobile SIMD comparison recorded

Device evidence on `feature/tg-010-wasm-worker`. The unmodified worker
at `dd30a2d` generated all 128 IDs correctly on nine foreground Chrome
requests. The five timed runs gave median decode 1.317 tok/s against
the historical native 2.656 tok/s. See the [timings](03-validation.md)
and [measurement method](02-implementation.md).

This adds evidence for TG-010 without changing the engine or completing
the offline web milestone. The [checklist](../../../TODO.md) retains
all roadmap markers.

## Publication against main

- [#42](https://github.com/jeremienunez/tacosGPU/pull/42) passed the
  [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52159005336),
  [model](https://github.com/jeremienunez/tacosGPU/actions/runs/52159005384)
  and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52159005372)
  checks and merged as `6377911`. The two histories in CHANGELOG and
  the active ICM pointer were reconciled in `5131081`.
- Published `5131081` to origin for [review against main](https://github.com/jeremienunez/tacosGPU/compare/main...feature/tg-010-wasm-worker).
  The browser code retains its own allocation path. The native CLI budget
  does not measure WASM or browser memory.
- Rechecked the merged tree locally using the [worker commands](../s4-wasm-worker/03-validation.md).
  The workspace passed 128 tests on both Rust 1.81.0 and 1.93.1, with 23
  ignored per compiler. The pinned worker tests, WASI core (110 passed,
  11 ignored), SIMD Q15/Q16, W06, module limits, TypeScript, formatting,
  lint and release builds passed. Chrome Linux reproduced the eight offline
  IDs, both cancellation paths, scalar restart and damaged-file rejection.
  The combined SIMD path measured 53,558 bytes gzip excluding the model.
  A separate Chrome Linux replay of the merged build matched all 128
  native IDs and the exact text. A second request yielded ID 25 on the
  same worker. Neither generation caused another network request.
  The earlier phone figures remain specific to `dd30a2d`.

Next, compare the same worker on the phone with the runtime network
disabled after load, including AbortSignal during prompt and output,
worker closure and a verified restart. Keep the CPU scheduling and
temperature timeline alongside any future throughput result.
