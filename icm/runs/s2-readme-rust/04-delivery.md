# TG-006 · README ready for review

`feature/tg-006-readme-rust` targets `main` after
[#61](https://github.com/jeremienunez/tacosGPU/pull/61) at `b409348`.
The [verified change](03-validation.md) at `83e1739` exposes the
Rust integration, OnePlus results, linked badges and FAQ. The existing
CLI crate is used from source. There is no package release or demo change.

For the next native API change, repeat [the two L03 runs](03-validation.md#two-callers-of-the-pinned-model)
from a clean checkout, including the independent consumer on the minimum
Rust toolchain. Keep the hardware inventory task open.
