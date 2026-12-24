pass

Review, 2026-12-24, on Linux x86-64, commit `3fd0e9b` plus the record of this
stage.

- The three kinds of change are three commits: `c372fc8` touches only the
  workflow, `3b65f18` only moves the kernel and updates what named the old
  file, `3fd0e9b` only holds the output of `rustfmt`.
- Each point of the [scope](01-scope.md) has its change, and the
  [deviations](02-implementation.md) are recorded: the version read from the
  manifest, no Clippy commit since nothing was reported, one closure whose
  braces the formatter removed.
- `python3 scripts/check_layout.py`: 66 code files within 200 lines, two
  older files held. The six files of the kernel folder hold between 25 and
  80 lines, the workflow 75.
- `python3 scripts/check_bdd.py`: 32 mapped Rust tests, 12 future scenarios,
  44 total, as before. No scenario and no test function is added, removed or
  renamed.
- The crate stays `no_std`, without allocation, dependency or `unsafe`:
  nothing under `src/matrix/` names `alloc`, `std` or `unsafe`, and
  `lib.rs`, `Cargo.lock` and the manifests do not differ from `main`.
- Nothing outside the scope moved: the diff against `51a2846` is empty under
  `src/gguf/`, `features/`, `fixtures/` and `reference/`.
- `git diff --check`: clean.

This gate covers structure and review. Compiler, test and platform results
belong to stage 03.
