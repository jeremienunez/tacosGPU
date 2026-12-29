# Composition of the home page

`correction/tg-010-home-page/pr-63` now holds the console, the claims, the
design tokens and the model menu, in
[#64](https://github.com/jeremienunez/tacosGPU/pull/64) for
[#63](https://github.com/jeremienunez/tacosGPU/pull/63). The
[checks](03-validation.md) ran on this branch. Nothing is deployed.

Next, the owner decides what runs the 4B, 9B and 27B on the page. Each entry
of [models.mjs](../../../web/site/models.mjs) names its engine: the menu opens
once one is there. Then talk to the page on a machine with a graphics card.
