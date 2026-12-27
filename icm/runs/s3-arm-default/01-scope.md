# TG-008 · Select the tested native path by default

Start from the [#40 merge](https://github.com/jeremienunez/tacosGPU/pull/40)
at `5fccffa`. The owner requests production integration and a four-thread,
4 GB OnePlus check. The [prior trial](../s3-thread-reuse/03-validation.md)
ran an exported copy. This run must use the actual workspace executables.
Follow [PO](../../../docs/PO.md) US-05/06/12, NFR-01/03/08, ADR-006,
[backlog](../../../TODO.md#s3--arm-and-memory), [CLI](../../../features/cli.feature)
and [generation measurements](../../../features/benchmark.feature).

- Use the existing exact four-row projection including scalar tails for
  the seven projections per block and the full vocabulary head. Bound
  helper reuse to one response and at most four threads including caller.
  Prefer this on eligible native ARM64 devices, retain an explicit
  single-thread scalar path and safe fallback on other devices or if
  helpers cannot start. No new dependency, unsafe block or OS code in core.
- Both the text command and the generation worker must share the same
  dispatch. Preserve ordinary text, trace, EOS, short-context and error
  behavior. Validate optional thread counts before model load. Report
  actual kernel and threads in the benchmark. Never label fallback as a
  successful pool run. Keep legacy research packets reproducible.
- Check deterministic projection parity, worker cleanup, input refusal
  and reporting. Use a normal release build on the OnePlus under the
  previous address limit with the same four CPUs, 512 slots, 15+128 IDs
  or EOS and a separate chat stop. Verify actual thread counts, output,
  timing, RSS and thermal status. Compare to the previous replay, retain
  failures, distinguish an integration check from a new speedup claim.
- Preserve the roadmap and open A01/A02 gates. Exclude GPU work, external
  publication, endurance, energy and cross-session worker reuse.
