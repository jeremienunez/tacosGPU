# TG-012 · RTX projection fix ready for review

[PR #55](https://github.com/jeremienunez/tacosGPU/pull/55) merged into
`main` at `fad0d63`. Both [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52279645907)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52279645760)
passed after the merge.

[PR #56](https://github.com/jeremienunez/tacosGPU/pull/56) opened
against that base at `c8ce806`. The [push](https://github.com/jeremienunez/tacosGPU/actions/runs/52279756395),
[review](https://github.com/jeremienunez/tacosGPU/actions/runs/52279796761)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52279796981)
succeeded. GitHub recorded its merge at `33eab0f` while RTX measurements
were running. Its tree is identical to the reviewed head. Both
[core](https://github.com/jeremienunez/tacosGPU/actions/runs/52281332758)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52281332772)
passed on the merge.

[#57](https://github.com/jeremienunez/tacosGPU/pull/57) merged the MIT license at
`38a857f`. The [RTX change](02-implementation.md) on
`feature/tg-012-rtx-projections` targets that revision of `main`.
The lab sources and data match the validated branch at `38d97dc`. The
interleaved implementation at `311fefe` reproduces the measured graph.
[Validation](03-validation.md) and the [French guide](../../../research/prefill/RTX.fr.md)
cover both layout trials, the four identical-output comparisons with
the old path and all five cases against BitGPU.

The optional setting is `SHARE_KV=architecture RTX_REDUCTION=fma`.
The standard worker, root README and roadmap automation are unchanged.
Individual trials, the offline demo and reproducible drivers are in
the local report archive. The committed data omit raw text, weights and browser artifacts.

Next use held-out prompts with close competing scores and another
Blackwell driver. Verify the retained arithmetic and paired timings
before any change to the default. W03 and release gates stay open.
