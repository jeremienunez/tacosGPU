# TG-013 · The command line judges a budget before it opens the model

Correction of [pull request 72](https://github.com/jeremienunez/tacosGPU/pull/72), merged at
`495a934`, on `correction/tg-013-competitor-baseline/pr-72-02` from there. A review of 2026-12-31
found that a budget of one byte cost one open and 5,945,120 bytes before its refusal, and that a
plan read the same directory twice. Reading the bound of the context in the file had broken what
the [memory page](../../../docs/MEMORY.md#native-buffer-budget) promises.

Acceptance, [M14 and M15](../../../features/memory.feature):

- A budget smaller than the admitted file and its probe byte is refused with that minimum, and
  the file is never opened. The minimum comes from the length that admits the file.
- The directory is read once, for the bound of the context and for the plan.
- Every other command gives the same bytes and the same code.

Outside: the default configuration of the command line.
