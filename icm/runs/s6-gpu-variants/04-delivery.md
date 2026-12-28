# TG-012 · Review and experiment handoff

The [benchmark](https://github.com/jeremienunez/tacosGPU/pull/47),
[desktop lab](https://github.com/jeremienunez/tacosGPU/pull/48) and
[Adreno setting](https://github.com/jeremienunez/tacosGPU/pull/49)
are open in dependency order. No merge was requested. Keep their review
heads intact. After merging each parent, retarget the next review to main
and verify the resulting tree and its checks.

The [new experiments](../../../research/prefill/DECODE.fr.md) are local
on `feature/tg-012-gpu-variants`, based on #49 at `33fa323`. Their
[validation](03-validation.md) covers the test matrix and thermal
interruption. Both are off by default. Next, measure per-kernel
synchronization and occupancy on the integrated Intel device at fixed
workloads before considering any automatic selection. Broader corpus
and sustained testing remain open.
