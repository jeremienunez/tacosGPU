# TG-006 · Local CPU command, 2026-12-27

[PR #33](https://github.com/jeremienunez/tacosGPU/pull/33) proposes
`feature/tg-006-cli` against `main` at `295fc9d`. The [implementation](02-implementation.md)
adds the offline command, tests and CI coverage. The [guide](../../../docs/CLI.md)
shows how to build it and reproduce the two reference continuations.
Users supply their own copy of the pinned model.

At `4e85fa2` all 14 checks passed. The [validation record](03-validation.md#native-linux-checks)
links the native Linux jobs for [L01–L05](../../../features/cli.feature).
The final documentation update records this evidence. Check the latest
PR revision before merging. The [PR history](https://github.com/jeremienunez/tacosGPU/pull/33)
tracks publication and merge status.

## Next task

Define an independent scalar F32 oracle for the logits of the two S12
prompts. Measure the differences from the [recorded reference](../../../docs/REFERENCE.md)
before choosing tolerances. The [backlog](../../../TODO.md) also keeps A01
open for a physical 4 GB ARM64 device at context 512, up to 128 tokens
or EOS, with quality, memory and throughput recorded.
