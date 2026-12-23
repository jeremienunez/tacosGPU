# 02 — Implementation

## Inputs
- Active run's `01-scope.md` and passing `01-scope.check.md`.
- [Engineering](../_shared/engineering.md), scoped source paths and BDD scenarios.
- [Format contract](../../docs/FORMAT.md) if working on tensor data.

## Process
Implement the smallest correct slice, with checked bounds and deterministic
reference fixtures. Preserve public behavior and portable fallback. Add mapped
BDD tests for changed behavior; never relabel a future scenario as implemented
if its actual expected behavior is not covered. Record deviations explicitly.

## Outputs
Changed code/tests/docs plus `runs/<run-id>/02-implementation.md` describing
actual paths, design decisions, tests and reproducible validation commands.

## Check
Write `02-implementation.check.md`: pass when scoped implementation and
meaningful tests exist, review finds no unresolved scope violation, and
`python3 scripts/check_bdd.py` plus `git diff --check` pass.
This is a structural/implementation gate, not executed Rust acceptance.
If incomplete or checks cannot run, fail with reason.
