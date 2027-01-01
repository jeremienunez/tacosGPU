# TG-013 · What a model asks of a card is counted from its file

Branch `feature/tg-013-execution-plan` starts from `feature/tg-013-file-capacities`, which is now
in `main` with [#81](https://github.com/jeremienunez/tacosGPU/pull/81),
[#84](https://github.com/jeremienunez/tacosGPU/pull/84) and
[#87](https://github.com/jeremienunez/tacosGPU/pull/87). Its pull request targets `main`. The
[scope](01-scope.md), the reference and the scenarios precede the
[implementation](02-implementation.md). [Validation](03-validation.md) gives the results, the
faults that no test sees and what was not run. The [guide of the graphics
card](../../../docs/WEBGPU.md), the [page of the record](../../../fixtures/hybrid/GPU_PLAN.md), the
backlog and the changelog say the same. The table of the scenarios, `docs/BDD.md`, follows with the
next slice.

This record covers the first of the three slices of its scope. The pull request and its GitHub
checks record publication and merge. The merge into `main` is the owner's.

Nothing changes for a page or for the command line: no program runs the plan yet.

Next task: the code that follows the plan on a card, with the five shaders that only the 1.7B
calls. The constants leave `crates/tacosgpu-web/src/resident.rs` with its first commit.
