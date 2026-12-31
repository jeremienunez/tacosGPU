# Work-item template

Create only the output for the current stage in `icm/runs/<run-id>/`.
Read the corresponding stage CONTEXT.md for the exact contract.

- 01-scope.md: task ID, requirement/scenario IDs, baseline, in/out of scope,
  exact input paths, expected behavior, failure cases, acceptance and dependencies.
  For a measured target: the leaf of the tree of conjectures, what it forbids, its threshold.
- 02-implementation.md: actual changes/paths, design rationale, tests added,
  deviations, known limitations, validation commands.
- 03-validation.md: tested revision, environment, commands, results, numerical
  tolerances, device/quality/workload for measurements, evidence links and gaps,
  and the verdicts of the tree of conjectures that moved.
- 04-delivery.md: actual shipped change, evidence, status updates, open items and
  concrete next action.

For each completed attempt, write `<stage>.check.md` with first line exactly
`pass` or `fail: <specific reason>`, followed by evidence, scope of the
check and any outstanding work. Missing execution is not evidence of success.
