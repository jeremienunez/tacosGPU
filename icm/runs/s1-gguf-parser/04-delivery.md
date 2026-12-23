# TG-001 delivery

Prepared for review as [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1), from
`feature/tg-001-gguf-reader` into `main`. It is open, not merged: merging is
the owner's decision. Commits: `c870e3f` (reader, tests, contract), `efc96b4`
and `3ad6c3d` (validation and delivery records), `438b286` (fixes asked by the
owner's review) and the commit that carries this version of the record.

- Delivered in the branch: the [GGUF v3 directory reader](../../../crates/tacosgpu-core/src/gguf/),
  its [contract](../../../docs/GGUF.md), scenarios [G02 to G10](../../../features/gguf.feature)
  with their [tests](../../../crates/tacosgpu-core/tests/gguf.rs), and the
  independent fixture check in the [oracle](../../../scripts/check_oracle.py).
- Added by the review: the `int64` bound on the element count, a hostile
  fixture that behaves the same on 32 and 64 bits, a registry that refuses
  duplicate test names, and a CI job that runs the core tests as WASM32 with
  [wasi_runner.mjs](../../../scripts/wasi_runner.mjs).
- Added by the file layout rule, as [pull request 3](https://github.com/jeremienunez/tacosGPU/pull/3) into the feature
  branch: the reader as a folder of eleven files, the oracle in three files,
  and [check_layout.py](../../../scripts/check_layout.py).
- [PR #4](https://github.com/jeremienunez/tacosGPU/pull/4) adds the accented path
  [regression test](../../../scripts/tests/test_layout.py) to both Linux CI jobs.
- Evidence: [validation record](03-validation.md) and [CI run 51441475451](https://github.com/jeremienunez/tacosGPU/actions/runs/51441475451)
  on x86-64, native ARM64 and WASM32 under WASI.
- Status updated: [TODO](../../../TODO.md), [BDD matrix](../../../docs/BDD.md),
  [README](../../../README.md) and [changelog](../../../CHANGELOG.md).
- Open: G01 is planned. No browser has executed the core. Five older Rust
  files still differ from `cargo fmt` (TG-003). The project license is still
  to be chosen by the owner (TG-002).

Next action: once the pull request is merged, cut a new branch from `main`
and scope TG-002's model work as a new run. Pin the tokenizer and a reference
runtime revision, read the whole pinned file with `Gguf::parse` after
checking its SHA-256, and compare shapes, offsets, types and scales with the
reference to close G01. Use the lab's offsets as a cross-check only.
