# TG-012 · Resident calibration impact

[Implementation](02-implementation.md), [results](03-validation.md)
and [French reproduction guide](../../../research/prefill/IMPACT.fr.md)
are ready on `feature/tg-012-calibration-impact` from `523128b`.
The driver at `ec95fb3` and reporter at `02e32c7` are ready for a
follow-up review targeting `main`. No release or change to the default
worker or root README automation. The committed data consist of compact timing and count
tables. Model weights and browser artifacts remain outside Git.

[Profiling #51](https://github.com/jeremienunez/tacosGPU/pull/51)
merged at `d27a32a`. [Adaptive attention #52](https://github.com/jeremienunez/tacosGPU/pull/52)
was retargeted to `main` and merged at `ba44bf5`.
[Device calibration #53](https://github.com/jeremienunez/tacosGPU/pull/53)
opened against `main` at `4a6ceec`. Only handoff documentation
changed between `523128b` and the review head. This experiment is
separate from that review. The local timing branch incorporates
the review head after the hardware trials. The driver, reporter
and worker files match the tested revisions.

The [review checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52269844949),
[branch checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52269807250)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52269845001)
passed for #53. It merged into `main` at `28586c9`. The timing branch
contains its complete feature history and the merge introduced no
additional file changes. The separate [startup control](03-validation.md#supplementary-startup-control-at-5ac04d5)
measured 32 first responses with unmodified workers. It confirms
a first-use penalty on this input.

Next test earlier or unconditional sharing on held-out lengths within a
resident worker. Check multiple prompt types and model-level scores
before considering a broader policy. W03 and release gates stay open.
