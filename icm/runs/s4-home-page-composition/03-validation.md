# Composition checks · 2026-12-29

[Run 52569386105](https://github.com/jeremienunez/tacosGPU/actions/runs/52569386105) passed at `e47acfd` on Linux x86-64 with
the pinned 248 MB file. Chrome 158.0.8127.88 on WASM SIMD printed W10 to W17
and W19 as passed. That runner decoded at 2.67 tok/s on one thread, one
observation on a shared machine. It has no graphics adapter.

Earlier runs of the branch failed on the page tests.

| Run | Commit | Cause |
| --- | --- | --- |
| [52568440395](https://github.com/jeremienunez/tacosGPU/actions/runs/52568440395) | `5cf210d` | The layout test detached the figures. The same fault stood in the page: a new chat removed them. Corrected in `44bb3a2`. |
| [52568724882](https://github.com/jeremienunez/tacosGPU/actions/runs/52568724882) | `44bb3a2` | The layout test read a full-width bar as cut text below 1,080 px. The test alone was corrected. |

| Scenario | Under Node | In Chrome with the model |
| --- | --- | --- |
| W10 | Six devices by stand-ins | No adapter, SIMD picked and opened, no graphics budget shown |
| W13 | Figures, memory and ribbon from known values | Five figures filled, empty memory ring |
| W16 | – | Seven sizes, 1,920 to 360 px, first visit and long answer, words inside the arch |
| W18 | Values, tokens and geometry of every file | – |
| W19 | Figures against the block, the plan and DEVICES | Four movements played and ended, none with reduced motion |
| W20 | Ten devices, as if every model ran | – |
| W21 | – | Closed rows with their reason, choice kept after a reload |

W11, W12, W14, W15 and W17 passed as in the [previous run](../s4-home-page-review/03-validation.md).
The Node side has 13 tests. BDD registry 128 mapped and 23 planned, ICM and
layout checks passed.

## Limits

- The three larger models don't run. Handing a conversation to another model
  is written but has no second model to try.
- Browsers cap or hide the memory they report, so Auto can stay under what a
  machine could hold.
- The conversation on a physical graphics card, Safari, Firefox and a
  physical phone remain unchecked.
