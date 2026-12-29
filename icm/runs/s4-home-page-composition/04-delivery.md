# Composition of the home page

`correction/tg-010-home-page/pr-63` now holds the console, the claims, the
design tokens and the model menu, in
[#64](https://github.com/jeremienunez/tacosGPU/pull/64) for
[#63](https://github.com/jeremienunez/tacosGPU/pull/63). The
[checks](03-validation.md) ran on this branch. Nothing is deployed.

The owner decided that BitGPU will never be an engine of the page. The 4B, 9B
and 27B run in our own package, with no external dependency. They stay closed
until TacosGPU computes their hybrid graph itself, in
[TG-013](../../../TODO.md#mobile-beta-and-production). Their entries in
[models.mjs](../../../web/site/models.mjs) then name the engine and the menu
opens. Next, talk to the page on a machine with a graphics card.
