# 01 — Scope

## Inputs
- [Active work](../active.md), [TODO](../../TODO.md), latest relevant [CHANGELOG](../../CHANGELOG.md).
- [PO](../../docs/PO.md), [BDD](../../docs/BDD.md), matching [features](../../features/).
- [Engineering](../_shared/engineering.md); relevant code from [context map](../../CONTEXT.md).

## Process
Identify a single vertical slice and baseline. Specify exact accepted/rejected
behavior, memory bounds, reproducible tests, dependencies and non-goals.
Separate synthetic checks from device/model acceptance. Resolve ambiguity
that would change the design; do not make unsupported performance promises.

A slice that states a measurable gain, share, duration or equality of outputs names
the leaf of the [tree of conjectures](../../research/conjectures/README.md) that it tests, or adds it there with
what it forbids and its threshold. Written in the scope, the threshold is written
before the measure.

## Outputs
`runs/<run-id>/01-scope.md` using [template](../_templates/work-item.md).

## Check
Write `01-scope.check.md`: pass only when scope, requirements, expected results,
input paths and exclusions are coherent and actionable. State why; no code or
runtime success implied. Otherwise fail with actionable blocker.
