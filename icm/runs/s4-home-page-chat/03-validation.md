# Clear chat and its full screen, checks · 2026-12-30

[Run 52788607354](https://github.com/jeremienunez/tacosGPU/actions/runs/52788607354)
passed at `440eb2b` on Linux x86-64 with the pinned 248 MB file. Chrome
158.0.8127.88 on WASM SIMD printed W10 to W17, W19, W21 to W29, W31, W32 and W35
to W38 as passed. That runner has no graphics adapter.

| Scenario | Result in Chrome |
| --- | --- |
| W16, W32 | Seven sizes from 360 to 1,920 px, on the site and in full screen |
| W35, W27 | Names of the box, the model menu from the keyboard, the choice kept after a reload |
| W37 | The button, Escape and the back button leave. A download and an answer go on |
| W12 | "What is my name?" got "Ada." from the exchange before it |
| W36 | "What is a GPU?" got one sentence, and the conversation shows the question alone |
| W21 | The next message opened the CPU path from the saved file, without the network |
| W28 | The chat grows from the place it had, and ends where it stands without motion |

The first run, at `c2391e8`, failed before W35. The layout check leaves its
made-up conversation on the page, which hid the title that the next step
pressed. The page was right and the check was corrected: the visit now starts
from a page loaded again.

## Limits

- The runner wrote 1.72 tokens per second. It says nothing about a phone.
- Think first has no engine to open it: W36 covers its thought under Node, with
  a stand-in.
- Nobody has looked at the pictures of the run. The layout is measured.
- A physical phone and its keyboard, a graphics card, Safari, Firefox and a real
  screen reader remain unchecked.
