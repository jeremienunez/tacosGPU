# Work item records

Inputs: [active.md](../active.md), [TODO](../../TODO.md), stage contract.
Process: choose a unique lowercase kebab-case run ID; use the
[work-item template](../_templates/work-item.md). Keep stable inputs linked;
record only task-specific decisions and actual evidence.

Outputs: a directory `runs/<run-id>/` containing these files, created in order:

| Stage | Output | Gate |
|---|---|---|
| 01 | 01-scope.md | 01-scope.check.md |
| 02 | 02-implementation.md | 02-implementation.check.md |
| 03 | 03-validation.md | 03-validation.check.md |
| 04 | 04-delivery.md | 04-delivery.check.md |

Check: do not create the next output until the prior gate is `pass`.
A gate without an output is invalid. No empty/future evidence files.
Use small text fixtures and links to external CI/artifacts; never commit weights,
credentials, personal prompts or uncontrolled binary artifacts.
