# TG-005 · Validation of the greedy loop, 2026-12-27

## Initial local run

Local patch on `9feb411ed85eaf1aad4e3d0741239e00bf276d33`. The checks
of the published baseline are separate. Linux x86-64, Rust 1.81.0,
Python 3.13.5, Node 24.24.0. Inputs were read-only in a sandbox without
credentials or network access. Native ARM64 was still outstanding at this point.

## Inputs tested

SHA-256 of each changed source, test, workflow, scenario and fixture
before the final documentation edits, relative to the project root.

```text
ee157989f81ebdce86d8f1791506422f73f5a113bc41d9c58b195930c040603f  .github/workflows/ci.yml
85171a790f4660d7c91afcbc48d89ceabeee0a8e676df3cd1b19acb4bf8c3a97  .github/workflows/model.yml
133e1c2def9922d92d1734c7dfd40e9a675df4a3f596846256ffd0ebebb3209b  crates/tacosgpu-core/src/lib.rs
cb7f310a07052274c355462a2db2b8b1b622a030db3d60beb51a32c7b27a35dc  crates/tacosgpu-core/src/session/greedy/mod.rs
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

These local samples compare IDs only.

## Native results and correction, 2026-12-27

The original gate read `fail: native ARM64 execution has not yet been verified for this patch`.
GitHub Actions then ran the candidate on native Linux x86-64 and ARM64.
Each row names the PR head, the temporary merge tested by Actions and
the two passing workflows.

| PR | Head | Tested merge | Core (6 jobs) | Pinned model (2 jobs) |
|---|---|---|---|---|
| [#31](https://github.com/jeremienunez/tacosGPU/pull/31) | [2d11072](https://github.com/jeremienunez/tacosGPU/commit/2d1107251d50aa88bc25a63aed4c02c35ac6372b) | `80c7242` | [52096348782](https://github.com/jeremienunez/tacosGPU/actions/runs/52096348782) | [52096348759](https://github.com/jeremienunez/tacosGPU/actions/runs/52096348759) |
| [#32](https://github.com/jeremienunez/tacosGPU/pull/32) | [09e09d4](https://github.com/jeremienunez/tacosGPU/commit/09e09d4cc7d83e34e943ccd5962e46a270f457b6) | `d5d3312` | [52098617727](https://github.com/jeremienunez/tacosGPU/actions/runs/52098617727) | [52098617736](https://github.com/jeremienunez/tacosGPU/actions/runs/52098617736) |

S01 and S09–S11 passed with both character tables on both Linux runners
and under WASI. The core workflow also passed the minimum Rust 1.81 job,
formatting, Clippy, release builds and the bare WASM check. In the model
workflow the two missing-file probes failed as intended. With the pinned
file, X10 and S12 passed serially on [ARM64](https://github.com/jeremienunez/tacosGPU/actions/runs/52098617736/job/161094031643)
and [x86-64](https://github.com/jeremienunez/tacosGPU/actions/runs/52098617736/job/161094031940).
S12 gave the same eight IDs and `Limit`, then `Blue` and `Eos` on the second prompt.

### Reproducing the correction

On Linux x86-64, the release test executable reached 518,980 KiB peak RSS
with default parallelism and 261,324 KiB with one test thread. Both runs
passed. Each test reads a separate copy of the file. These figures apply
only to the test process on that host. Use the [serial command](../../../docs/GENERATION.md)
with the pinned file, and omit `--test-threads=1` to compare.

- [f01c3dd](https://github.com/jeremienunez/tacosGPU/commit/f01c3dd1f1d03373540e85846e4ba5f7e1735e09)
  exposed three parallel examples. The two guides and the test header
  passed after `09e09d4`. Both examples already using one thread still passed.
- [0d7a32e](https://github.com/jeremienunez/tacosGPU/commit/0d7a32e9917a32c40a58c038150bc62909e197f9)
  reproduced four false passes with `--skip bdd_s12`, `bdd_x10`, `--list`
  or Cargo's `--no-run`. At [41fa9f3](https://github.com/jeremienunez/tacosGPU/commit/41fa9f314e47cd52645e53c1cf9e1de1efe61a1e),
  `python3 scripts/tests/test_model_text_commands.py` passed locally on
  all five sources and rejected all seven invalid variants. This update
  changes only the Python check. The runtime evidence above still applies.

Throughput, long contexts on a device, browser execution, CLI support,
general logit thresholds and A01 remain outside this result.

### Follow-up checks on 4d84bde

At [4d84bde](https://github.com/jeremienunez/tacosGPU/commit/4d84bdef0a3dcd1ae76108ef0b3e091b535c8e88),
the [x86-64 model job](https://github.com/jeremienunez/tacosGPU/actions/runs/52106107890/job/161118122648)
passed V04 and stopped before B07. While fetching the pinned BitGPU
files, curl received HTTP 503 four times and exited with code 22.
The [ARM64 job](https://github.com/jeremienunez/tacosGPU/actions/runs/52106107890/job/161118122923)
passed that download step. The x86-64 attempt gives no X10 or S12 result.

The [core run](https://github.com/jeremienunez/tacosGPU/actions/runs/52106107895)
and that failed attempt remain in the history. The follow-up changes
only this record and its gate note. Check the [latest #32 runs](https://github.com/jeremienunez/tacosGPU/pull/32/checks)
for both architectures before integrating into [#31](https://github.com/jeremienunez/tacosGPU/pull/31).
