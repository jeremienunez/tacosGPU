# TG-012 · Calibration ready for review on main

The [scope](01-scope.md), [implementation](02-implementation.md) and
[verification](03-validation.md) cover the opt-in lab only. The
[French guide](../../../research/prefill/CALIBRAGE.fr.md) includes
commands and links to the compact session data. Local outputs include
the interactive comparison, both standalone pages and JSON/CSV
exports. No weights, raw prompts or browser profiles were added to Git.

The two prerequisite reviews were published in order. With the
heads below, all applicable push and review workflows succeeded.
Roadmap publication is skipped on pull requests by design.

1. [#51](https://github.com/jeremienunez/tacosGPU/pull/51), `90ec084`
   against `main` at `4e6a6a6`.
   [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52266743428),
   [real model](https://github.com/jeremienunez/tacosGPU/actions/runs/52266743543)
   and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52266743574).
2. [#52](https://github.com/jeremienunez/tacosGPU/pull/52), `2a90035`
   against the branch of #51.
   [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52266748830)
   and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52266748825).

#51 merged into `main` at `d27a32a`. After retargeting #52 to `main`,
GitHub retained the successful checks on the same head. The merge
tree computed against the new base matched the tested tree exactly.
#52 merged at `ba44bf5`. Both merges retain their feature commits.

The calibration branch `feature/tg-012-device-calibration` starts at
`2a90035`, now part of `main`. Its review targets `main` independently
of any further timing experiments. The standard engine, root README
and progress workflow are unchanged. W03 and G4 remain open.

Before enabling automatic selection, compare the measured, original
and fixed sharing strategies on held-out lengths in one resident
worker. Measure how many requests are needed to recover the loading
cost. The observed lead over BitGPU does not answer either question.
