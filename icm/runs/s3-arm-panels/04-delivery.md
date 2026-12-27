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

## Parent branches

On 2026-12-27 [#37](https://github.com/jeremienunez/tacosGPU/pull/37)
landed at [6150960](https://github.com/jeremienunez/tacosGPU/commit/6150960686a29946c2e66d5e861fb3d26e1a2e41)
with the tested head `08c411b` as its second parent. All 15 applicable
PR and push checks passed. The roadmap publish job runs only on main.
The separate Codex review service reported a quota limit and submitted
no review. No approval or review finding was inferred from that failure.
On main, all ten jobs passed across [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52135321904),
[Bonsai](https://github.com/jeremienunez/tacosGPU/actions/runs/52135321884)
and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52135321863).
Both published SVGs at `f97ccda` show 86/138.

[Draft #38](https://github.com/jeremienunez/tacosGPU/pull/38) was retargeted
to main at the same head `2373b9a`. All 25 filenames and the full binary
diff matched the former stacked diff byte for byte. GitHub retained the
[existing checks](https://github.com/jeremienunez/tacosGPU/pull/38/checks),
including the [Bonsai run](https://github.com/jeremienunez/tacosGPU/actions/runs/52134222216).
All 15 applicable checks passed. Those runs started before retargeting.
The old and new base trees are identical. A local merge-tree check
reproduced the exact tree of the tested PR merge. The draft stays open.
