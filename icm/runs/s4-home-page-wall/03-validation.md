# Wall and loader checks · 2026-12-29

[Run 52589137549](https://github.com/jeremienunez/tacosGPU/actions/runs/52589137549) passed at `cc73854` on Linux x86-64 with
the pinned 248 MB file. Chrome 158.0.8127.88 on WASM SIMD printed W10 to W17,
W19 and W22 to W24 as passed. That runner has no graphics adapter.

[Run 52588946206](https://github.com/jeremienunez/tacosGPU/actions/runs/52588946206) failed at `17a1be3`: the empty box that holds
the mark reached past the right edge, so the page scrolled sideways at
1,440 px. W16 found it. Corrected in `cc73854`.

| Scenario | Under Node | In Chrome with the model |
| --- | --- | --- |
| W22 | Every block spells its sixteen bytes of the README, signs of the mark follow the outline, the ground is covered once | Seven sizes: mark centred on the arch, wall never above it, console low then under the header |
| W23 | Rings of 2 to 30 signs, 1.85 MiB each, bits of the received bytes | A whole download seen in 232 steps, loader and mark within 3 % of each other, no percentage, then check, done and idle |
| W24 | Three families from the folder, each with its licence | Gabarito and Figtree loaded, digits of one width |

The other page scenarios passed in the same run. The Node side has 16 tests.
BDD registry 128 mapped and 26 planned, ICM and layout checks passed.

## Limits

- Chrome ran with reduced motion for these positions. The rise of the
  console, the wave and the fold were not judged by eye in a browser.
- A physical graphics card, Safari, Firefox and a phone remain unchecked. A
  browser without `:has()` keeps the console up, by design and untested.
