# TG-008 · First ARM panel experiment ready for review

Local `feature/tg-008-arm-projections`, based on profiler `2373b9a`
from [#38](https://github.com/jeremienunez/tacosGPU/pull/38). No
push or PR for this branch. See the [method](../../../docs/PANELS.md)
and [device measurements](03-validation.md). The two Android JSON packets
and their CSV summary are under artifacts/panels outside Git.

The matched gain at 32 and 512 visible tokens completes S2/profile only.
A02, runtime dispatch, comparison against llama.cpp, energy and sustained
throughput remain open. Next add an explicit full-generation comparison
including the final vocabulary head, verify each output and score row
and measure before considering a default change.
