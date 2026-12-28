# TG-012 · Static family selection for review

[PR #55](https://github.com/jeremienunez/tacosGPU/pull/55) merged into `main` at `fad0d63`. It targeted
`main` at `5a60b0e` with head `7ac5614`. Its
[branch](https://github.com/jeremienunez/tacosGPU/actions/runs/52276638690),
[review](https://github.com/jeremienunez/tacosGPU/actions/runs/52276692711)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52276692537)
succeeded. Publication of the generated graphics is skipped for reviews.

The [optional implementation](02-implementation.md), [results](03-validation.md)
and [French guide](../../../research/prefill/ARCHITECTURE.fr.md) are
ready for a separate review on `feature/tg-012-architecture-policy`
against `main`. The merge of #55 preserved the tested base tree.
The subsequent RTX projection work stays on its own branch. The standard engine, README and roadmap automation are
unchanged. The local offline report includes two optional HTML builds,
the benchmark protocol, pilot-independent measurements, the two GPU
score checks and the separate four-lane RTX run. No model weights or
raw prompts are in Git.

The tested policy is deliberately opt-in. The Intel choice helped
consistently. The data do not support enabling permanent sharing by
default for the Adreno family. RTX results varied by input. Next test
a narrow score margin on a broader corpus using ordered projection
reductions. Compare the cost of recomputing close decisions with
that of using four lanes throughout. Keep W03 and release gates open.
