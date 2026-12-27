# Correction for the browser worker

`correction/tg-010-wasm-worker/pr-43` starts from `7b04139` and targets
`feature/tg-010-wasm-worker`. It corrects the [PR #43](https://github.com/jeremienunez/tacosGPU/pull/43)
release link. The [regression and fix](03-validation.md) change no
generation logic, resource bound or feature acceptance status.

Review the missing-binding assertions and the env import declaration
together. After validation, merge this correction into the feature
and check the new PR #43 head against main. The browser milestone
remains open for the [mobile follow-up](../s4-mobile-generation/04-delivery.md).
