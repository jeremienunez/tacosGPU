# TG-007 · Short CPU and memory sweep

The owner replaced the single-thread duration target with a quick survey.
Use the [previous pinned worker](../s2-generation/02-implementation.md)
and [Bonsai protocol](../../../docs/BENCHMARK.md) on the same OnePlus.
Increase CPU parallelism within one generation from 1 to 2 to 4, also
increase KV capacity from 512 to 1024 to 2048 slots. Keep both controls
at 512, one process at once, maximum 4,000,000,000 virtual bytes. Use the
15+8 even-numbers fixture, reference IDs and quota stop. Compare each
output and report measured resident use, throughput and thermal status.
Stop on capacity failure, thermal warning or divergence. Preserve the
production no_std core. Use a disposable experimental copy for threading,
no external crates. No aggregate parallel requests or A01/A02/T01 claim.
