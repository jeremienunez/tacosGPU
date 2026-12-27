# TG-005 · Local validation of the greedy loop, 2026-12-27

Local patch on `9feb411ed85eaf1aad4e3d0741239e00bf276d33`. The checks
of the published baseline are separate. Linux x86-64, Rust 1.81.0,
Python 3.13.5, Node 24.24.0. Inputs were read-only in a sandbox without
credentials or network access. The native ARM64 gate is still open.

## Inputs tested

SHA-256 of each changed source, test, workflow, scenario and fixture
before the final documentation edits, relative to the project root.

```text
ee157989f81ebdce86d8f1791506422f73f5a113bc41d9c58b195930c040603f  .github/workflows/ci.yml
85171a790f4660d7c91afcbc48d89ceabeee0a8e676df3cd1b19acb4bf8c3a97  .github/workflows/model.yml
133e1c2def9922d92d1734c7dfd40e9a675df4a3f596846256ffd0ebebb3209b  crates/tacosgpu-core/src/lib.rs
cb7f310a07052274c355462a2db2b8b1b622a030db3d60beb51a32c7b27a35dc  crates/tacosgpu-core/src/session/greedy.rs
70b33fa5fab5ad7b877fede5e7843a17e5f3fc8bd7619933f70c9579d3f66da7  crates/tacosgpu-core/src/session/mod.rs
845274cb66ea5657d684b072ecfef40e02eaa06a0b00855b14163db393db4fc8  crates/tacosgpu-core/tests/generation.rs
40d1670e736bde2468ec22bc61790e2bd568306dd1aebd61626add9e18a09563  crates/tacosgpu-core/tests/model_text.rs
ba263fdc3e9f09d7bbb8c40c02a3864614e1c530f2d4acaad51cc41757efa2d3  crates/tacosgpu-core/tests/session_allocation.rs
a764f59a67f5891c0e64e486aa38928fc1f5901a48662a26ab159a654396584c  features/generation.feature
79332897c4c0ae9486624fdb9aaea6ad16377de3f573c3cb4445cab592c5ebe3  features/roadmap.feature
1af22e7b3661cfad8bb2c06cf1891f01be54489d697981c3404234bb32a80930  fixtures/session/greedy.tsv
d0c9f6a05846aff08fb78a01d11eb1a8db2ab5c51c720584a2c489755c431f98  scripts/generation_scores.py
```

## Results

The [stage commands](../../03_validation/CONTEXT.md) ran locally with
the following results. All listed positive commands exited zero.

| Command or check | Evidence |
|---|---|
| `python3 scripts/check_bdd.py` | 101 mapped tests, 11 planned |
| `python3 scripts/check_oracle.py` | 7,680 signed/block cases, five golden expectations, FP16 and GGUF oracles |
| `python3 scripts/check_icm.py`, `python3 scripts/check_layout.py`, `git diff --check` | Structure valid, 178 code files in bounds, clean whitespace |
| `python3 scripts/generation_scores.py --check` | Six decisions, 30 F32 words, zero tolerance |
| `python3 scripts/tests/test_workflow_paths.py` | Both workflows and their mutation checks passed |
| `cargo test --workspace --locked --offline` | 102 passed, 10 ignored |
| `cargo test --locked --offline -p tacosgpu-core --features tiny-character-table` | 99 passed, 10 ignored |
| `cargo build --workspace --release --locked --offline` | Passed |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | Passed with both character tables |
| `cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1` | 98 passed and 10 ignored with each table, Node with --no-incremental-marking |
| `cargo check --locked --offline --tests -p tacosgpu-core --target aarch64-unknown-linux-gnu` | Cross-check only |
| Rust 1.100.1 as in the CI lint job | `cargo fmt --all --check` and Clippy on all targets with warnings denied, default and tiny tables, passed |

The older Clippy 1.81 reports format_collect in conversation.rs:162
and fingerprint.rs:18, also on the unchanged base. Its scoped check of
the library and the generation, session_allocation and model_text tests
passed after fixing the digest formatter. The first layout check of the
workflow found 201 lines. It now has 200 and passes.

S01 checks six decisions in both schedules. The two KV histories match
isolated replay word for word. S09–S11 check ties, nonfinite scores, bad
lengths, failure recovery, stop precedence and zero allocation requests
in the counted section, with a successful positive control. Eight local
mutations all failed their intended tests. They selected the last tie,
accepted NaN, advanced a different ID, dropped EOS or the limit, checked
only the first prompt ID, stopped before EOS in a full cache or forgot
a terminal result.

## Real file

With TACOSGPU_BONSAI_GGUF pointing at the pinned 248,302,272-byte file
whose digest is in [the reference](../../../fixtures/bonsai-1.7b/reference_outputs.tsv),
run `cargo test --release --locked --offline -p tacosgpu-core --test model_text -- bdd_s12 --ignored --nocapture`.
The engine gave 220, 16, 17, 11, 220, 16, 19, 11 then Limit, and 10331
then Eos. S12 passed on x86-64. X10 passed separately on the base.
Without the file each filtered test failed as expected. The remaining
ignored tests were not replayed locally. See [generation](../../../docs/GENERATION.md)
for how to run both sequentially.

These samples compare IDs only. No timing, general logit tolerance,
mobile, browser, native ARM64 or A01 acceptance is claimed.
