# TG-006 · CLI validation

Revision `3388f8f2c0018cde5b284dc71d7bac64b0b7980d` on
`feature/tg-006-cli`, based on `295fc9d`. Linux x86-64, Rust 1.81.0,
Python 3.12.14 and Node 24.22.3. Formatting and linting used Rust 1.101.0.
The [stage commands](../../03_validation/CONTEXT.md) ran from the repository root.

## Workspace

| Command or check | Local result |
|---|---|
| `python3 scripts/check_bdd.py` | 106 mapped tests, 11 scenarios planned |
| `python3 scripts/check_oracle.py` | 7,680 signed/block cases, five golden expectations, FP16, projections and GGUF passed |
| `python3 scripts/check_layout.py`, `python3 scripts/check_icm.py`, `git diff --check` | File lengths, gate order, local links and whitespace passed |
| `python3 scripts/tests/test_bdd.py` | Missing binding and duplicate across crates rejected |
| `python3 scripts/tests/test_workflow_paths.py` | 39 model paths and 20 reference paths. Rejected 77 and 44 altered workflows respectively |
| `python3 scripts/tests/test_model_text_commands.py` | Both suites run serially and without filters in CI and the guides |
| `cargo test --workspace --locked --offline` | 104 passed, 14 ignored by default, zero failures |
| `cargo test --locked --offline -p tacosgpu-core --features tiny-character-table` | 99 passed, 10 ignored |
| `cargo build --workspace --release --locked --offline` | Passed |
| `cargo fmt --all --check` and both [CI Clippy invocations](../../../.github/workflows/ci.yml) | Passed with warnings denied |
| Core `wasm32-unknown-unknown` checks and `wasm32-wasip1` tests | Both character tables passed. Each WASI run had 98 passed and 10 ignored |

All 41 Python commands in the native [core workflow](../../../.github/workflows/ci.yml)
passed locally. The two workflow files parsed as YAML, and the shell steps
in the model workflow passed `bash -n`. The external BitGPU downloads and
the other model suites remain part of the full hosted run.

The initial L01 diagnostic assertion matched the help text's mention of
a stop. It now checks for an actual stop line. The first path check
treated `pinned.rs` as a core test. The script now reads the package
from each Cargo invocation and checks the CLI sources too.

## CLI behavior

[Reproduction commands](../../../docs/CLI.md#memory-and-reproducibility).
The pinned GGUF was fetched outside the checkout with
`scripts/fetch_pinned_model.sh`. Its size and SHA-256 matched
[the reference](../../../fixtures/bonsai-1.7b/reference_outputs.tsv).
Without `TACOSGPU_BONSAI_GGUF`, all four explicitly requested pinned
tests failed for the missing variable.

- L01 and L02 passed offline. In a separate copy eight changes each
  failed the expected test. They accepted zero context, a repeated
  chat flag, excess or empty input, omitted a flush or the final UTF-8
  drain, forced tracing or ignored a write error.
- The Rust 1.81 release suite passed all four pinned tests serially.
  This run used the same executable sources as `3388f8f`. During the run
  the test harness gained automatic cleanup of the temporary system file.
  At `3388f8f`, the complete release suites for `command` and `pinned`
  passed again under Rust 1.101.0, two and four tests respectively.
- L03 checked all 15 input IDs, the eight output IDs
  `220 16 17 11 220 16 19 11`, the exact bytes `2031322c2031342c`
  and `stop Limit`. L04 matched all 33 chat IDs, then only `10331`,
  the bytes of `Blue` and `stop Eos` at context 34.
- L05 rejected the 15-token prompt at context 14. At 15 it gave
  `ContextFull` with quota one and `Limit` with quota zero. All three
  left stdout empty. The fourth test rejected empty, invalid UTF-8 and
  excessive stdin with a verified model.
- Additional process checks rejected files one byte too short or too
  long and a same-size file with the wrong digest. Empty or invalid
  system input, a combined byte overrun and excess chat overhead failed.
  A one-token input at contexts 512 and 2048 stopped at quota zero.
  At context one, quota `usize::MAX` gave `ContextFull`. With stdout
  redirected to `/dev/full`, the CLI exited 1 on flush without a stop line.

## ARM64 cross-builds

```sh
cargo check --locked --offline --all-targets -p tacosgpu-cli --target aarch64-unknown-linux-gnu
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo build --release --locked --offline -p tacosgpu-cli --target aarch64-unknown-linux-musl
```

Both cross-build checks passed. The static build also passed with
Rust 1.101.0. `readelf` reported an AArch64 executable without a dynamic
section. The [initial gate](https://github.com/jeremienunez/tacosGPU/blob/4e85fa2229aede7a85a04ecc9ea5483f1799e9fc/icm/runs/s2-cli/03-validation.check.md)
remained open because this machine could only cross-compile for ARM64.

## Native Linux checks

On 2026-12-27 [PR #33](https://github.com/jeremienunez/tacosGPU/pull/33)
ran at [4e85fa2](https://github.com/jeremienunez/tacosGPU/commit/4e85fa2229aede7a85a04ecc9ea5483f1799e9fc).
Only documentation changed since `3388f8f`. The [push](https://github.com/jeremienunez/tacosGPU/actions/runs/52111851204)
passed all six core jobs. The PR jobs tested the candidate merge
`537f436` with `main` at `295fc9d` on Ubuntu 24.04 with Rust 1.100.1.

| Checks | Linux x86-64 | Native Linux ARM64 |
|---|---|---|
| Workspace including L01–L02 | [Passed](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882723/job/161136575032) | [Passed](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882723/job/161136574955) |
| Pinned Bonsai including L03–L05 and invalid stdin | [4 CLI tests passed](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882713/job/161136574307) | [4 CLI tests passed](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882713/job/161136574585) |

Both runners first rejected all four explicitly requested CLI tests
without `TACOSGPU_BONSAI_GGUF`. With the verified file, each ran the
[serial suite](../../../docs/CLI.md#memory-and-reproducibility) with zero
failures, skips or filters. The two continuations, boundary stops and
input refusals matched the local results. The [core workflow](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882723)
also passed the Rust 1.81, formatting, Clippy, WASM and WASI checks.

In a separate Linux x86-64 pipe test at `4e85fa2` with Rust 1.101.0,
an unbuffered reader received byte `20` while the process was still
running. Without tracing, the complete L03 output was `2031322c2031342c`,
stderr was only `stop Limit` followed by a newline and the exit code was 0.

## Remaining work

Separate work remains for the independent F32 oracle and [A01](../../../features/roadmap.feature)
on a physical 4 GB ARM64 device. No throughput, peak memory, browser
or device claim follows from the process tests.
