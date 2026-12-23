# 04 — Delivery

## Inputs
- Active run's 01–03 outputs and passing gates.
- [TODO](../../TODO.md), [CHANGELOG](../../CHANGELOG.md), [BDD](../../docs/BDD.md),
  [README](../../README.md), actual changed files and CI/commit evidence.

## Process
Review the diff, update only evidenced status, record decisions and limitations.
Prepend the agent changelog entry. Link test evidence and the next concrete task.
Do not declare a release or product milestone without its own gates.
Publish through the [branch workflow](../../CONTRIBUTING.md); no force push, no credentials.

## Outputs
Updated status documents and `runs/<run-id>/04-delivery.md`.
If switching tasks, create the next run and update [active.md](../active.md).
Record the intended publication status honestly; update it after publication.

## Check
Write `04-delivery.check.md`: pass when handoff documents match validation,
`python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
`git diff --check` pass, and delivery record clearly identifies what was
actually shipped or prepared for review. Do not claim a push before confirmation.
