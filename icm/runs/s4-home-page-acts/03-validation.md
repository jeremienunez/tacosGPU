# Copy and Try again checks · 2026-12-29

[Run 52614246787](https://github.com/jeremienunez/tacosGPU/actions/runs/52614246787)
passed at `9360ec1` on Linux x86-64 with the pinned 248 MB file. Chrome
158.0.8127.88 on WASM SIMD printed W10 to W17, W19 and W22 to W29 as passed.
That runner has no graphics adapter.

| W29 | Result |
| --- | --- |
| Under Node | The button says Copied or Selected, then takes its name back, also after two presses |
| Copy in Chrome | The clipboard holds the words of the last answer. One pair of buttons, under the last answer |
| Try again in Chrome | From the keyboard: a second exchange with the same question, the draft kept, focus on Stop, the first answer read again |
| After a stop | Try again is offered. The second answer itself was not run |

## What the model answered

On the one question asked twice, "Say hello.", the second answer was the same,
word for word, even with the first one in the context. The sampler is greedy
and the model repeats what it reads. On a finished answer, Try again can bring
nothing new. This is one question, not a measurement of how often.

## Limits

- The Selected case ran with stand-ins, not in a browser that refuses.
- A physical graphics card, Safari, Firefox, a phone and a real screen reader
  remain unchecked.
