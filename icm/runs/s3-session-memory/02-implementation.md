# TG-009 implementation

The baseline had no interruptible constructor or checked aggregate arena.
The new tests first failed to compile for these missing symbols, and the
CLI rejected the new budget flag as unknown. See the [scenarios](../../../features/memory.feature).

- [SessionLayout](../../../crates/tacosgpu-core/src/memory/arena.rs) checks
  the combined F32 slice limit and lends disjoint rows with safe Rust.
  [Greedy](../../../crates/tacosgpu-core/src/session/greedy/mod.rs) validates
  prompt IDs before polling and preserves terminal results. M09 and M10
  cover a one-value shortfall, guard values, cancellation and fresh reuse.
- [Prepared](../../../crates/tacosgpu-cli/src/request.rs) owns a single
  arena. Normal and cancellable runs share helper allocation, prefill and
  decode. A fresh cache starts at zero visible positions on every call.
- [NativePlan](../../../crates/tacosgpu-cli/src/budget.rs) plans the
  pinned CLI with a verified directory. It counts both message buffers,
  the full file with its probe byte, the tokenizer and helper rows.
  A shortfall against the file alone is known before opening it. Otherwise
  an admitted generation rechecks the full digest with the thread count
  selected during planning. No default process memory ceiling is added.
- [M11](../../../crates/tacosgpu-cli/tests/pinned.rs) uses a sparse
  wrong-payload file to distinguish admission from the full loader.
  [M12](../../../crates/tacosgpu-cli/tests/allocation.rs) counts scalar
  allocations and frees using test-only allocator forwarding. The helper
  path checks join counts separately. Both run in the real-model workflow.

Run the stage baseline, the CLI pinned and allocation suites in release
mode with the verified GGUF, the native ARM64 core and allocation checks,
and the workflow command/path tests. No new dependency or change to
projection arithmetic, automatic thread selection or benchmark output.
