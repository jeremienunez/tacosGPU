# TG-006 · README and MVP roadmap, 2026-12-27

The [documentation branch](https://github.com/jeremienunez/tacosGPU/compare/main...feature/tg-006-readme)
targets `main` after [#33](https://github.com/jeremienunez/tacosGPU/pull/33) at `70e3d5d`.
The [project page](https://github.com/jeremienunez/tacosGPU/commit/be689f008bd430e2b0ecff39d5816f7eaa7966fd)
and [sprint indicator](https://github.com/jeremienunez/tacosGPU/commit/d0fc60a64ca95dbed9d81570216db4f9254631ec)
update the [README](../../../README.md) and [backlog](../../../TODO.md).
The [asset index](../../../docs/assets/readme/ASSETS.md) explains how
to keep the two widths, themes and sprint labels consistent.

Prepared for review with the [validation record](03-validation.md).
Confirm the latest PR checks before merging. The [changelog](../../../CHANGELOG.md)
preserves the CLI and model evidence. The runtime, public API and
[BDD matrix](../../../docs/BDD.md) are unchanged.

## Next task

Compare full logits at matching positions for the two S12 prompts
using an independent scalar F32 oracle. Set tolerances from observed
differences. Run A01 separately on a physical 4 GB ARM64 device before
making throughput or peak memory claims.
