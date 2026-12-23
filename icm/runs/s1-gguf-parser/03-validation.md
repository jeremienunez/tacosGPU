# TG-001 validation

Tested revisions, 2026-12-23, branch `feature/tg-001-gguf-reader`: `c870e3f`
on one local machine, then `efc96b4` on GitHub runners. `efc96b4` adds this
record and status documents to `c870e3f`. The Rust sources, tests and
scripts are the same in both. The owner's review then asked for changes:
[the last section](#review-fixes-438b286) covers `438b286`, which carries them.

## CI on native runners

[Run 51437360015](https://github.com/jeremienunez/tacosGPU/actions/runs/51437360015) of `Core correctness` passed for `efc96b4` with
rustc 1.100.1. The [pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51437394222) of the same commit
also concluded successfully.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | registry, oracle, ICM, 17 + 9 mapped tests, 1 benchmark test, 1 doctest, release build and both smoke runs passed |
| `test (ubuntu-24.04-arm)`, native aarch64 | same steps and counts, all passed |
| `wasm-check` | the core compiled for `wasm32-unknown-unknown` |

## Local environment

Linux 6.12 x86-64, Intel Xeon Platinum 8167M, commands pinned to 2 cores.
rustc and cargo 1.95.0, rustc 1.81.0 for the declared minimum version,
Python 3.9.25. Offline, locked dependencies.

## Local results

| Command | Result |
|---|---|
| `python3 scripts/check_bdd.py` | 26 mapped Rust tests, 13 future scenarios, 39 total |
| `python3 scripts/check_oracle.py` | three sections passed, the GGUF fixture included |
| `python3 scripts/check_icm.py` | passed with this record in place; next stage 03_validation |
| `cargo test --workspace --locked --offline` | 17 + 9 mapped tests, 1 benchmark test and 1 doctest passed |
| `cargo +1.81.0 test --workspace --locked --offline` | same counts, all passed |
| `cargo clippy --workspace --all-targets --locked --offline` | no warning |
| `cargo build --workspace --release --locked --offline` | passed |
| `cargo run --release … -p tacosgpu-bench -- 64 129 5 binary` and `ternary` | both report `"equal":true` |
| `cargo check … -p tacosgpu-core --target wasm32-unknown-unknown` | passed (compilation only) |
| `git diff --check` | clean |
| `rustc` on `lib.rs` as an rlib, then on `research/edge/lab.rs` | the lab still builds against the core (not run) |

The nine GGUF tests are `bdd_g02`, `bdd_g03_gguf_q1_by_name`,
`bdd_g04_gguf_typed_tensors`, `bdd_g05_gguf_metadata_values`,
`bdd_g06_gguf_limits`, `bdd_g07_gguf_invalid_names`,
`bdd_g08_gguf_invalid_ranges`, `bdd_g09_gguf_header_rejects` and
`bdd_g10_gguf_directory_prefix`.

## Adversarial coverage

- G02 parses every prefix of the 896-byte reference file. The 712 prefixes
  that cut the directory return `Truncated`; longer ones that miss payload
  bytes return `DataOutOfBounds`.
- G02 also alters each of the 712 directory bytes in three ways. Every result
  is a typed refusal or a directory that the test then walks: lookups by
  name agree with file order, and each payload is aligned, inside the file
  and borrowed in place. No panic occurred.
- The Rust fixture builder and the Python writer agree on the reference file:
  same length and same FNV-1a-64 digest, `0x7edb0b4e14ca72fc`.
- 28 single-point alterations of the reader, applied one at a time, each make
  at least one scenario fail. This was a throwaway script, not part of CI.

## Real directory, informative only

The first 8 MiB of the file pinned in
[probe.sh](../../../research/edge/probe.sh) were fetched with one ranged
request and read with the `gguf_directory` example. The prefix was not
compared against the pinned SHA-256, which needs the whole file.

- 32 metadata pairs, 310 tensors, alignment 32, data offset 5,945,120.
- 113 F32 tensors (495,616 bytes) and 197 Q1_0 tensors (241,861,536 bytes).
- Required length 248,302,272 bytes, the size the lab pins for the download.
- Tensor bytes total 242,357,152 with 197 Q1_0 matrices, the figures the
  [edge report](../../../research/edge/RESULTS.fr.md) derives from the model
  dimensions.
- The 310 names, types, shapes, offsets and sizes equal those of a separate
  Python walk of the same prefix.
- The 308 per-layer offsets hard-coded in
  [model_probe.py](../../../research/edge/model_probe.py), and its embedding
  offset, are the offsets the reader gives for the tensors of those names.
- The example read 7,340,032 bytes and exits with status 1 on a prefix, as it
  does for any file shorter than its directory requires.

This is not G01: no payload was read, no scale or tokenizer was checked, and
nothing was compared with a reference runtime.

## Gaps

- WASM32 runs under WASI with Node.js only. No browser executed the core,
  and no 32-bit ARM target ran the tests.
- No fuzzing beyond the exhaustive prefix and single-byte sweeps of one file.
- `cargo fmt --all --check` still reports five files that predate
  `rustfmt.toml`. The new files and `lib.rs` are clean.

## Review fixes, `438b286`

The [review](https://github.com/jeremienunez/tacosGPU/pull/1) of `3ad6c3d` reported a G02 failure on WASM32 and a missing
bound on the element count. Both were reproduced before any change:

- Built for `wasm32-wasip1` and run under Node.js, `bdd_g02` failed at the
  string-array case with `StringTooLong` where the test expected `Truncated`.
  The 17 older scenarios passed. A panic aborts on that target, so the
  eight other GGUF tests did not run in that attempt.
- With the reader of `3ad6c3d` and the new regression cases, on x86-64,
  `parse_directory` accepted a Q1_0 tensor of shape [128, 2^56], whose 2^63
  elements leave `int64` while its packed bytes fit a 64-bit `usize`.

[CI run 51441475451](https://github.com/jeremienunez/tacosGPU/actions/runs/51441475451) of `Core correctness` passed for `438b286` with
rustc 1.100.1, and so did the [pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51441483364).

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | registry, oracle, ICM, 17 + 9 mapped tests, 1 benchmark test, 1 doctest, release build and both smoke runs passed |
| `test (ubuntu-24.04-arm)`, native aarch64 | same steps and counts, all passed |
| `wasm-check` | the core compiled for `wasm32-unknown-unknown` |
| `wasm-test`, new | 17 + 9 mapped tests and the doctest passed as `wasm32-wasip1` under Node.js 22.23.5 |

Local runs on the same tree, Linux x86-64:

- The whole list of the first section again: registry, oracle, ICM, tests
  with cargo 1.95.0 and with 1.81.0, Clippy without warning, release build,
  both smoke runs, `wasm32-unknown-unknown` compilation, `git diff --check`.
- `cargo test -p tacosgpu-core --target wasm32-wasip1` under Node.js 26.15.1:
  17 + 9 mapped tests and the doctest passed.
- With the element count multiplied without a check, started at zero, or a
  zero dimension let through, G02 or G07 fails each time.
- On a throwaway copy with the nine GGUF tests repeated in a third file, 35
  definitions for 26 names, `check_bdd.py` now exits with an error that lists
  the nine names. It also still refuses a test that no scenario maps.

No dependency and no `unsafe` were added. The reader gained one checked
multiplication per dimension.

## Reader split, `9402b46` to `598dfa2`

Second correction of pull request 1, [pull request 3](https://github.com/jeremienunez/tacosGPU/pull/3): the reader and
the oracle are split to respect the limit of 200 lines per code file.

Failure kept: at `aa54dee`, before the split, `python3 scripts/check_layout.py`
exited with `code files over 200 lines: ['crates/tacosgpu-core/src/gguf.rs:
761 lines', 'scripts/check_oracle.py: 256 lines']`.

[CI run 51444651744](https://github.com/jeremienunez/tacosGPU/actions/runs/51444651744) of `Core correctness` passed for `598dfa2` with
rustc 1.100.1.

| Job | Result |
|---|---|
| `test (ubuntu-24.04)`, x86-64 | registry, three oracle sections, ICM, 17 + 9 mapped tests, 1 benchmark test, 1 doctest, release build and both smoke runs passed |
| `test (ubuntu-24.04-arm)`, native aarch64 | same steps and counts, all passed |
| `wasm-check` | the core compiled for `wasm32-unknown-unknown` |
| `wasm-test` | 17 + 9 mapped tests and the doctest passed as `wasm32-wasip1` under Node.js 22.23.5 |

Local runs on the same tree, Linux x86-64, each once:

- `check_layout.py` passed: 40 code files within 200 lines, three older files
  held at their length, tests exempt. CI does not run this check.
- Registry, oracle and ICM checks passed.
- `cargo test --workspace` with cargo 1.95.0 and with 1.81.0: 1 + 17 + 9 tests
  and the doctest passed. Clippy on all targets gave no warning.
- Release build and both smoke runs: `"equal":true`.
- `wasm32-unknown-unknown` compiled. `wasm32-wasip1` tests under Node.js
  26.15.1: 17 + 9 and the doctest passed.
- `rustfmt --check` passed on the new files.
- Every non-blank line of the old `gguf.rs` is in the new files, compared
  after removing `pub(super)`, except the single `use` line and one comment
  that named `Gguf::read`, a function that does not exist. The new files add
  88 lines: file headers, imports, the folder map and the export list.

No test was changed, so the nine GGUF tests exercise the split reader through
the same public interface as before.

Then pull request 2 was merged into the feature (`66a7792`), the feature was
merged back into this branch (`2bf78cc`, conflicts in four record files, none
in code) and `9e26b6b` added `check_layout.py` to the `test` job.
[CI run 51454131307](https://github.com/jeremienunez/tacosGPU/actions/runs/51454131307) passed for `9e26b6b` on the four jobs. Both `test`
jobs printed `File layout: 40 code files within 200 lines` and passed the same
17 + 9 mapped tests; `wasm-test` passed them as `wasm32-wasip1`.

### Accented paths in [PR #4](https://github.com/jeremienunez/tacosGPU/pull/4) for [PR #1](https://github.com/jeremienunez/tacosGPU/pull/1)

On Linux x86-64 with Python 3.12 and Git 2.56, `python3 scripts/tests/test_layout.py`
failed at `ed1f6e1`. The checker from `aa54dee` skipped `référence.rs` at 201 lines.
With `git ls-files -z`, the checker accepts 200 lines and rejects 201 both before
and after `git add`. BDD, oracle, ICM and layout checks passed. Rust 1.81 passed
workspace tests, release build, both smoke runs, WASM compilation and WASI tests.
