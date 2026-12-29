# Roadmap status — Web MVP (S6)

The README and TODO link to the live weighted view of the existing backlog.
The bar is a static SVG image refreshed by Actions, not JavaScript in Markdown.
Click it for the complete roadmap. GitHub image caching and scheduled run
delays mean it is not an instantaneous countdown.

## Source and weights

`TODO.md` is the source of truth. Selected evidence deliverables through S6
carry an invisible marker immediately after the checkbox:
`<!-- eta:S3/neon:5 -->`. The ID is stable across text edits; stage and weight
are explicit. Weights are relative effort estimates (1 small decision, 2 small
deliverable, 3 substantial, 5 complex, 8 exceptional), initially assigned by
the contributor, not measured development hours. Checked boxes contribute all
their weight; reopened items contribute zero. Revisions and new tasks may move
the percentage backwards. Repeated correction/history entries and optional
experiments are excluded, as are S7+; no sprint is called delivered just from
its percentage. Keep markers on tracked tasks and add one when a new MVP
deliverable enters scope. Check boxes only with linked evidence as before.

## Reading the bar

Each marked task contributes its full weight when all of its criteria
are met. For example, JSON and CSV exports are available, but the
combined [benchmark item](../TODO.md#generation-benchmarks) also requires
a 30-minute run. A short RTX comparison leaves the sustained comparison
open. See [device evidence](DEVICES.md) for partial results.

The integer percentage rounds down. Work on the [mobile research
plan](../TODO.md#mobile-scaling-experiments), including 4B, 9B, 27B and
MoE, has no weight in S0–S6. Community files do not earn additional
points. BDD counts refer to scenarios, a separate
unit from weighted points.

## ETA

The Python generator reads first-parent TODO snapshots, so it observes work
integrated into main, not branch activity or PR counts. Historical snapshots
before these markers existed are unknown. Scope changes (IDs, weights, stages)
reset the comparable observation window. For 14- and 28-day windows, it requires
at least seven calendar days of stable scope, three net new checked tasks, a
positive net weight gain and completion changes on at least two UTC dates.
No estimate is shown if the last 14 days have no net weight gain.
Remaining points divided by the observed net points/day, rounded up to whole
days, yields an estimate; the displayed range spans qualifying windows (one
value if only one qualifies or both agree). This is not a statistical confidence
interval or a promise, and does not model dependencies or staffing. If evidence
is insufficient or activity stalls, the SVG says Collecting history. At full
completion it says Complete, which is not an independent release decision.

## Automation

Run `python3 scripts/tests/test_roadmap.py` and
`python3 scripts/roadmap_status.py --output /tmp/tacosgpu-roadmap`
from a checkout with full history. The copies under `docs/assets/readme`
are snapshots for local preview. The [desktop](https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress.svg)
and [mobile](https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress-mobile.svg)
images in the README and TODO come from `automation/roadmap-status`.
The [workflow](../.github/workflows/roadmap.yml) checks PRs read-only.
It publishes changed images on main pushes, an hourly schedule and
manual dispatch on main, without force pushes or commits to main. It uses the repository's
Actions token and needs contents-write permission for the publishing job.
If rules prohibit this, the workflow reports failure and the last good assets
remain available. No deployment server or third-party API is needed.
