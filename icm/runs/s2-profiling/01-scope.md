# TG-007 · Profile a real block at two prefix lengths

Start `feature/tg-007-profiling` at `690f9cb` from the local generation
branch. Follow [the backlog](../../../TODO.md#generation-benchmarks),
[PO](../../../docs/PO.md) US-12, NFR-01/03 and §8. The ongoing phone
campaign is independent. Leave A01, A02, speedups and tuning outside scope.

Use the [CLI pin](../../../crates/tacosgpu-cli/src/model.rs), the 15 input
IDs of even-numbers from [the record](../../../fixtures/bonsai-1.7b/reference_outputs.tsv)
cycled to 32 and 512 tokens, and the [production block](../../../crates/tacosgpu-core/src/block/advance.rs).
Build the causal prefix for block zero. At each endpoint measure the seven
projections and grouped attention separately with three warm-ups and five
samples. Require identical finite state, key and value words to production
before reporting. Keep a bounded F32 working set, report component sizes
and process VmHWM separately. The benchmark belongs in the native bench
crate, with no instrumentation in core. No new dependencies.

GB05–06 cover input refusals and a pinned execution. Reject an unverified
model, unsupported sizes and divergent results. Verify the default build,
tiny data, WASM and WASI baselines and the actual pinned command locally.
