# Correction checks · 2026-12-29

[Run 52562060507](https://github.com/jeremienunez/tacosGPU/actions/runs/52562060507)
passed at `15e27e8` on Linux x86-64, with the pinned 248 MB file. Chrome
158.0.8127.88 on WASM SIMD printed W10 to W17 as passed. The page and its
engine gave the same answers as in the [first run](../s4-home-page/03-validation.md).
That runner decoded at 1.61 tok/s on one thread, one observation on a shared
machine.

[Run 52561770456](https://github.com/jeremienunez/tacosGPU/actions/runs/52561770456)
had failed at `bf51ef5` after W16 and W11. The test still loaded the model
module from its former folder. `15e27e8` corrects the test alone.

| Scenario | Under Node | In Chrome with the model |
| --- | --- | --- |
| W10 | Six devices by stand-ins | No graphics card, SIMD picked and opened |
| W11 | Address equals the pinned revision | Download, progress, answer |
| W12 | Full window, refused message | Second turn recalled a name from the first |
| W13 | Figures from known times | Six figures filled |
| W14 | Engine reopened after a stop | Stop, new chat, next answer |
| W15 | Wrong size refused | Saved copy opened without a download, then removed |
| W16 | – | Six sizes, 1920 to 360 px |
| W17 | Files, imports, content policy | Every request answered, no error logged |

W09 passed natively on x86-64 and ARM64 and as WASI.

Local, Rust 1.100.1 and Linux x86-64: BDD registry 128 mapped and 19 planned,
independent oracles, ICM, layout, license, formatting, Clippy, workspace tests
131 passed with 24 opt-in tests ignored, release build, WASM32 check, the
worker tests as WASI, eight module tests and nine page tests.

## Limits

The conversation on a physical graphics card, Safari, Firefox and a physical
phone remain unchecked, as in the first run.
