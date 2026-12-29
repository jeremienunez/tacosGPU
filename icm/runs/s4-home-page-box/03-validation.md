# Chat box checks · 2026-12-29

[Run 52592803079](https://github.com/jeremienunez/tacosGPU/actions/runs/52592803079) passed at `2eef670` on Linux x86-64 with
the pinned 248 MB file. Chrome 158.0.8127.88 on WASM SIMD printed W10 to W17,
W19 and W22 to W28 as passed. That runner has no graphics adapter.

| Scenario | Under Node | In Chrome with the model |
| --- | --- | --- |
| W25 | The signs of an answer, of a folded exchange and of a question read back as their bytes | Two real exchanges: text kept, last one woven, first one folded, signs hidden from a reader, log quiet once whole |
| W26 | The row above the field reads back as the message, for two widths | Bits of a typed word, names of the field and button, focus on Stop after Enter, a held key ignored, Enter stops, focus back in the field |
| W27 | Area of each arch against the file it stands for, for each model chosen | One full arch, native list with its label |
| W28 | – | Rise half way and at its end, 128 waves, fold into three arches, Ask turned into Stop, with motion on |

W16 now draws a folded exchange, a long one and a failure at seven sizes: the
band and the tabs keep to the edges of the sheet and nothing scrolls sideways.
The Node side has 19 tests. BDD registry 128 mapped and 30 planned, ICM and
layout checks passed.

## Limits

- W28 checks positions at two moments of each movement. Nobody has yet judged
  the movements by eye in a browser.
- The names, the focus and the quiet log were checked. A real screen reader
  was not used.
- A physical graphics card, Safari, Firefox and a phone remain unchecked.
