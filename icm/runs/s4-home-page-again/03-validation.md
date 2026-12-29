# Try again after a stop, checks · 2026-12-29

[Run 52630261442](https://github.com/jeremienunez/tacosGPU/actions/runs/52630261442)
passed at `d4fdb6d` on Linux x86-64 with the pinned 248 MB file. Chrome
158.0.8127.88 on WASM SIMD printed W10 to W17, W19 and W22 to W29 as passed.
That runner has no graphics adapter.

| W29 | Result |
| --- | --- |
| Finished answer, Node and Chrome | Copy alone |
| Answer cut at 128 tokens, Node | Copy alone |
| Stopped answer, Node | Copy and Try again, or Try again alone when no word came |
| Try again in Chrome | "Say hello." stopped at "Hello", then asked again from the keyboard: the whole answer, the same as when it is asked once |
| The rest in Chrome | A second exchange, the draft kept, focus on Stop, then Copy alone |

## Limits

- One question was stopped and asked again.
- A physical graphics card, Safari, Firefox, a phone and a real screen reader
  remain unchecked.
