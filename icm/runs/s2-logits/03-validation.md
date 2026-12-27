# TG-006 · Full score validation on Linux x86-64

Branch `feature/tg-006-logits` from `ac5414a`. The [implementation](02-implementation.md)
at `792ea7f3a121549f258db9bb233d3351dee75fa8` was tested on 2026-12-27.
The [measurements and commands](../../../docs/LOGITS.md) give the numeric
limits, denominators, decisions, worst positions and reproduction procedure.

## Calibration and comparison

The local GGUF had 248,302,272 bytes and the SHA-256 from the [directory](../../../fixtures/bonsai-1.7b/reference_directory.tsv).
Before choosing limits, two separate release-mode Rust 1.101.0 drivers
replayed each of the 57 positions. One used the production session.
The other compiled only the standalone oracle and weight reader.
An external NumPy 2.3.5 calculation compared their binary rows in F64.

The [pinned runtime](../../../docs/REFERENCE.md#run-it) built with CMake
3.31.6 and GCC 14.2.0. The `reference_run` target used llama.cpp
`868803eb50d0c014f8c68a6ab94a877e90920416`. With two threads,
`scripts/reference_outputs.py --check` with `--exact` and `--keep`
reproduced 186 identical lines. Both S12 output files matched the
digests in [reference_outputs.tsv](../../../fixtures/bonsai-1.7b/reference_outputs.tsv).

The release S13 test with `TACOSGPU_LLAMA_ROWS` set reproduced the
calibration results. It checked 3,488,387 and 5,156,746 scores. No
non-finite scores, near ties or winner differences occurred. Each of the
ten decisions matched, including EOS. The worst F32 errors were
5.722046e-6 absolute and 4.361209e-6 relative at magnitudes ≥ 1.
The [57 compact rows](../../../fixtures/bonsai-1.7b/scalar_logits.tsv)
printed by the test matched the independently extracted rows line by line.
The largest absolute engine difference from llama.cpp was 0.20603514,
at chat position 28, ID 110768. The regular samples missed that peak.

This full comparison ran before the final test-only additions in
`2a9599f`, which extended S14 to unsampled vocabulary IDs and clarified
S13 failure output. The oracle, limits and inference code stayed identical.
The release test at `792ea7f` also passed with `TACOSGPU_LLAMA_ROWS`
unset, matching the CI inputs. Its two F32 maxima and all 57 golden
rows were identical. Seven negative invocations failed as expected.
The model variable was missing once. For the GGUF and again for the
raw reference rows the test refused a short file, a long file and a
same-size file with the wrong SHA-256.

## Local checks

Rust 1.81.0 ran the [baseline](../../03_validation/CONTEXT.md) with
Node 24.22.3 for WASI. Rust 1.101.0 ran the release comparison, formatting
and Clippy. Python 3.12.14 ran the independent checks.

| Check | Result |
|---|---|
| Workspace tests with the lockfile offline | 108 passed, 15 ignored by default |
| Core with `tiny-character-table` | 103 passed, 11 ignored |
| Release workspace build, `cargo fmt --all --check`, both Clippy invocations with warnings denied | Passed |
| Core with both tables on `wasm32-unknown-unknown` | Both checks passed |
| Core with both tables on `wasm32-wasip1` | 102 passed and 11 ignored per run, including a pass for S14 |
| BDD registry, layout, ICM, whitespace | 108 bindings, 11 planned, all checks passed |
| Core workflow Python commands | 41 passed locally, including the independent oracles. The core and model workflows parsed as YAML and their shell steps passed `bash -n`. |
| Tests of workflow paths and serial commands | 75 altered model workflows and 44 altered reference workflows rejected. Both path lists cover the new oracle and fixture. |

Eight isolated changes each failed their intended offline test. These
reversed bit order, read future keys, paired query heads incorrectly,
stopped checking errors at ID 75000, weakened the relative bound,
accepted a non-finite reference, required an exact tie and changed EOS.
The core workflow uses synthetic inputs for its BitGPU script checks.
The separate hosted runs on downloaded BitGPU inputs remain pending.

## Platform limits

```sh
cargo check --locked --offline --target aarch64-unknown-linux-gnu -p tacosgpu-core --test model_logits
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo +stable test --release --no-run --locked --offline --target aarch64-unknown-linux-musl -p tacosgpu-core --test model_logits
```

The GNU target check passed. The musl build produced a statically linked
AArch64 test executable. Native ARM64 execution is pending. Run both
the [core](../../../.github/workflows/ci.yml) and [model](../../../.github/workflows/model.yml)
workflows before closing this gate. A01 still needs a physical 4 GB ARM64
device. This run establishes no speed, energy or memory measurements.
