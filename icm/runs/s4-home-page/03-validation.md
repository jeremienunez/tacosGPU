# Home page checks · 2026-12-29

[Run 52559253253](https://github.com/jeremienunez/tacosGPU/actions/runs/52559253253)
passed at `cfeca50` on Linux x86-64, with the pinned 248 MB file.

- **Native.** The worker crate answered the public `chat-with-system` case of
  the [fixtures](../../../fixtures/bonsai-1.7b/README.md) with `Blue`, ID 10331,
  then EOS. It refused a conversation that ends with an answer. The plain
  text test still passed.
- **Chrome 158, WASM SIMD.** The [page test](../../../web/tests/site-browser.mjs)
  sent a first message, which fetched the model from Hugging Face, and got an
  answer. The engine served by the page gave the same `Blue` and ID. A second
  turn recalled a name given in the first. Stop, restart, a new chat, a
  second visit from the saved copy and its removal passed. No request left
  before the first action, and no error was logged.
- **Layout.** No cut text, overlap or sideways scroll at 1920, 1440, 1024,
  768, 390 and 360 px wide. The chat fits one screen at each size.

That runner decoded at 1.58 tok/s and read at 1.86 tok/s on one thread. This
is one observation on a shared machine, not a benchmark.

Local checks on Rust 1.100.1: workspace tests 131 passed with 24 opt-in tests
ignored, formatting, Clippy, BDD, oracles, layout, license, ICM and web
module tests. Nine Node tests cover the built page.

## Limits

No runner has a graphics card, so the conversation was not run through WebGPU
with the real model. The Node tests cover only the pick of that path. No
Safari, Firefox or physical phone was used. An earlier run found a missing
icon, two cut figures and a cut label, all fixed before this one.
