# TG-006 — weighted README roadmap

Baseline: main ac5414a2, PR #34. Replace the static sprint-order graphic
with a weighted status of evidence-backed TODO tasks through S6 (web MVP).
The PO and existing roadmap BDD scenarios remain authoritative; no engine
or device scenario changes status here.

Inputs: TODO.md, docs/PO.md, features/roadmap.feature, README.md, existing
desktop/mobile SVGs, Git first-parent TODO history.

Acceptance: named, positive relative weights on selected real checklist
items; checked boxes alone supply completion, optional experiments and S7+
excluded. Render desktop and mobile SVGs with weighted progress, ETA only
when sufficient stable history exists, and a clickable link to the backlog.
Test invalid markers, reopenings, scope changes, insufficient history, full
completion and SVG escaping. Publish verified assets on a generated-only
branch, not main, from trusted main workflow runs. PRs run read-only checks.
No runtime dependencies, release commitment, or device/throughput claim.
