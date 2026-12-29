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
Safari, Firefox or physical phone was used.

## Earlier runs

The page workflow failed six times before `cfeca50`. The conversation itself
answered in every run that reached it.

- [52556382167](https://github.com/jeremienunez/tacosGPU/actions/runs/52556382167):
  the test expected more context than two short turns use.
- [52556924471](https://github.com/jeremienunez/tacosGPU/actions/runs/52556924471):
  a label was cut at 360 px.
- [52557133728](https://github.com/jeremienunez/tacosGPU/actions/runs/52557133728):
  the longest backend name was cut.
- [52557887882](https://github.com/jeremienunez/tacosGPU/actions/runs/52557887882):
  two times were cut at 1440 px.
- [52558224352](https://github.com/jeremienunez/tacosGPU/actions/runs/52558224352):
  the start panel was 65 px too tall at 1024 x 768.
- [52558544884](https://github.com/jeremienunez/tacosGPU/actions/runs/52558544884):
  the page had no icon, which logged an error.

Core correctness failed from `d302f7e` to `cfeca50`, for example in
[52559253296](https://github.com/jeremienunez/tacosGPU/actions/runs/52559253296),
because TODO linked this record before it was committed. All workflows passed
on `7d03fe1`, the head of [#63](https://github.com/jeremienunez/tacosGPU/pull/63),
with `main` at `ca5ce2e` merged in.
