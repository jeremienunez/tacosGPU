# TG-012 · Review and experiment handoff

The three prerequisite reviews reached `main` in order.

| Review | Merge commit | Base at merge |
|---|---|---|
| [#47 · Benchmark](https://github.com/jeremienunez/tacosGPU/pull/47) | `15267a7` | `3a8ac98` |
| [#48 · Desktop lab](https://github.com/jeremienunez/tacosGPU/pull/48) | `2cafa68` | `15267a7` |
| [#49 · Adreno profile](https://github.com/jeremienunez/tacosGPU/pull/49) | `3679648` | `2cafa68` |

GitHub retained the passing [review checks](03-validation.md) after
retargeting #48 and #49 to `main`. Each merge tree matched the tested
tree. The experimental branch starts at the #49 head `33fa323`, which
has identical contents to the #49 merge at `3679648`.

The [new experiments](../../../research/prefill/DECODE.fr.md) are ready
for separate review against `main` on `feature/tg-012-gpu-variants`.
Their [validation](03-validation.md) covers the test matrix and thermal
interruption. Both are off by default. Next, measure per-kernel
synchronization and occupancy on the integrated Intel device at fixed
workloads before considering any automatic selection. Broader corpus
and sustained testing remain open.
