# Interpretable Context Methodology (ICM)

Adapted from [RinDig/icm-architect](https://github.com/RinDig/icm-architect).
The folder tree is the execution map: one job per stage, explicit context
contracts, narrow inputs, durable outputs and machine-checkable gates.

## Entry

1. Read [active.md](active.md) to identify the work item.
2. Read [engineering rules](_shared/engineering.md).
3. Open only the next stage contract and the files it names.
4. Use the stable work-item paths in [runs/CONTEXT.md](runs/CONTEXT.md).
5. Stop advancement at the first missing or failed gate. Repair that stage or
   record the blocker. Never bypass it by writing a fictitious pass.

| Stage | Job |
|---|---|
| [01_scope](01_scope/CONTEXT.md) | Pin the problem, inputs and measurable acceptance |
| [02_implementation](02_implementation/CONTEXT.md) | Small tested change, reference fixtures, no scope drift |
| [03_validation](03_validation/CONTEXT.md) | Actual execution evidence, numerical and platform checks |
| [04_delivery](04_delivery/CONTEXT.md) | Status, handoff, reproducibility and next task |

Each stage has a markdown output and a separate check record. A gate starts
with exactly `pass` or `fail: <reason>`; no gate file means pending.
A passed scope is not a passed implementation. The checker validates structure,
not the truth of test results: evidence must come from real commands or CI.

## Adaptation for a code repository

The Rust source tree remains unchanged. Stable requirements live in the PO,
BDD and engineering rules, not repeated in each run. Run artifacts are grouped
by work ID under `runs/` rather than separate output folders in each stage.
This supports independent work items and keeps related evidence together.
No ICM runtime, generated index or additional Rust dependency is required.
The default is one active item; update the pointer when switching work.
