pass

Review correction, 2026-12-24, `d649376`. The M05 and M08 tests extend
their original scenarios. The registry maps 32 tests. The layout check
passes with 194 lines in `scripts/model_memory.py`. `git diff --check`
passes against the tree of `8aaa569`. The core adds no allocations or dependencies.

Review, 2026-12-24, on Linux x86-64, working tree on `8fcc27e` plus the
documents of this stage.

- `python3 scripts/check_bdd.py`: 32 mapped Rust tests, 12 future scenarios,
  44 total. `git diff --check`: clean. `python3 scripts/check_layout.py`: 61
  code files within 200 lines; the nine files of the memory folder hold
  between 19 and 104 lines, the script 178.
- Each row of the scope's acceptance table has its test: M04 to M07 in
  `tests/memory_model.rs`, M08 in `tests/model_memory.rs`, one function per
  scenario tag.
- Each refusal of the scope has its case in M05 or M06: architecture, absent
  key, wrong type, zero, block without its projection, contradicting
  dimensions, block beyond the count, context bounds, overflow.
- The crate stays `no_std`, without allocation, dependency or `unsafe`:
  nothing under `src/memory/` names `alloc` or `unsafe`, and `Cargo.lock`
  and the manifests do not differ from `main`.
- The reader, the kernels and the benchmark do not differ from `main`: the
  diff against `e032301` is empty under `src/gguf/`, for `matrix.rs` and
  `q1.rs`, and under `crates/tacosgpu-bench/`.
- No weight, prompt or credential is added. The recorded figures are 11
  lines of numbers.
- The five scenarios are tagged `@implemented`, which in this repository
  means a matching test exists, not that it passed on every platform.
- The [deviations](02-implementation.md) are recorded, and the reading of
  NFR-03 is left to the owner.

This gate covers structure and review. Compiler, test and platform results
belong to stage 03.
