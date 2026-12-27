# TG-008 · Independent Q1_0 rows on ARM64

Start from `2373b9a` of the [profiler](../s2-profiling/04-delivery.md)
on `feature/tg-008-arm-projections`. Follow [US-06, NFR-01 and §8](../../../docs/PO.md)
and [TG-008](../../../TODO.md#s3--arm-and-memory). Measure one single-thread
candidate in the first block of the pinned Bonsai 1.7B Q1_0 GGUF.

Expose a safe four-row projection alongside [gemv_f32](../../../crates/tacosgpu-core/src/q1.rs).
Keep unchanged [packing](../../../docs/FORMAT.md#interleaved-ggml-q1_0-payload),
F32 products, column-order F64 sums, typed refusals and scalar remainder.
No heap, matrix copy, unsafe code, dependencies or default inference changes.
Exercise signs, signed gains, extreme products, all remainder lengths and
invalid buffers. Compare finite outputs bit for bit.

Extend [profile](../../../crates/tacosgpu-bench/src/bin/profile/main.rs)
with opt-in paired timing. Use the same model, host, CPU, binary and input
for both variants at 32 and 512 visible IDs. Alternate order within the
process, check every replay against production, retain three warm-ups and
five measured samples per method and compare medians of the seven projections
summed per sample. Keep raw data outside Git. Keep [A02](../../../features/roadmap.feature)
open for llama.cpp, thread counts, energy and sustained generation. No
automatic dispatch or model-wide performance claim in this slice.
