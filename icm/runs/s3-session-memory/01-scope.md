# TG-009 · Native memory admission and reusable sessions

[PO](../../../docs/PO.md) US-07, ADR-004, NFR-03/09/11 and S3. Start at
`54329cd`, the merge of [#41](https://github.com/jeremienunez/tacosGPU/pull/41).
Core, real-model and roadmap workflows passed on the PR and merge.
[M01–08](../../../features/memory.feature) already cover arithmetic and
[S11](../../../features/generation.feature) covers the greedy loop.
The current CLI still loads the file first and allocates four separate rows.

- M09. In `crates/tacosgpu-core/src/memory`, safely partition a single F32
  allocation into exact contiguous KV, state, block work and logits. Check
  byte overflow including wasm32, short slices and a trailing guard.
- M10. In `crates/tacosgpu-core/src/session`, allow cooperative cancellation
  at prompt and output token boundaries. Exercise fresh restart over used
  storage against the small model in `tests/support/session_record.rs`.
- M11. In `crates/tacosgpu-cli/src`, expose a directory-only plan and optional
  byte budget before reading tensor payloads or stdin. Include the whole file
  once, tokenizer, bounded I/O, work rows and thread scratch. Check exact
  admission and one byte short at 512 and 2048 against the pinned GGUF and
  [ledger](../../../fixtures/bonsai-1.7b/memory_plan.tsv). Preserve defaults.
- M12. Count actual allocations and frees for ten successive scalar requests
  per context on the pinned model. Verify no per-token allocations or growth,
  cancellation, helper cleanup and restart. Check on Linux and exercise native
  ARM64. Run the [validation baseline](../../03_validation/CONTEXT.md).

A budget covers explicitly sized engine buffers for one invocation. It does
not reserve physical RAM or cover the allocator, runtime, queues or stacks.
No fixed device cap, KV compression, throughput or latency claim. Browser
workers, GPU loss and W05 remain independent. Preserve the README automation.
