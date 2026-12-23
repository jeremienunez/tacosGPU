# TG-001 delivery

Prepared for review as [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1), from
`feature/tg-001-gguf-reader` into `main`. It is open, not merged: merging is
the owner's decision. Commits: `c870e3f` (reader, tests, contract), `efc96b4`
(validation record) and the commit that carries this record.

- Delivered in the branch: the [GGUF v3 directory reader](../../../crates/tacosgpu-core/src/gguf.rs),
  its [contract](../../../docs/GGUF.md), scenarios [G02 to G10](../../../features/gguf.feature)
  with their [tests](../../../crates/tacosgpu-core/tests/gguf.rs), and the
  independent fixture check in the [oracle](../../../scripts/check_oracle.py).
- Evidence: [validation record](03-validation.md) and [CI run 51437360015](https://github.com/jeremienunez/tacosGPU/actions/runs/51437360015)
  on x86-64, native ARM64 and WASM32 compilation.
- Status updated: [TODO](../../../TODO.md), [BDD matrix](../../../docs/BDD.md),
  [README](../../../README.md) and [changelog](../../../CHANGELOG.md).
- Open: G01 is planned. The tests have not run on a 32-bit target and WASM32
  is not executed. Five older Rust files still differ from `cargo fmt` (TG-003).
  The project license is still to be chosen by the owner (TG-002).

Next action: scope TG-002's model work as a new run. Pin the tokenizer and a
reference runtime revision, read the whole pinned file with `Gguf::parse`
after checking its SHA-256, and compare shapes, offsets, types and scales
with the reference to close G01. Use the lab's offsets as a cross-check only.
