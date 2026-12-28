# TG-011 · Review handoff

The [generation branch](https://github.com/jeremienunez/tacosGPU/compare/feature/tg-011-webgpu...feature/tg-011-webgpu-generation)
was pushed at `7ddff31` after the [desktop checks](03-validation.md).
It contains the [resident decoder](../s5-resident-decode/04-delivery.md)
and [standalone page](../../../docs/WEB.md#open-a-single-html-file).
It stacks on [#45](https://github.com/jeremienunez/tacosGPU/pull/45).
The generated file is a build artifact. The GGUF remains local.

Check the review base against main once #45 lands. Verify the browser
on mobile separately. No production release, cloud deployment, ARM
graphics checks or sustained-performance claim is included.
