# TG-003 — toolchain hygiene, first slice: format, lint and minimum version in CI

## Requirements and baseline

[TODO](../../../TODO.md), TG-003: check formatting and Clippy on a Rust runner and
fix failures separately; establish CI regression gates without adding runtime
dependencies; bring the code that predates the [layout rule](../../../CONTRIBUTING.md)
under 200 lines. The [development notes](../../../docs/DEVELOPMENT.md) say that only the
newer files follow `rustfmt.toml` and that the older ones wait for TG-003.

Baseline `51a2846`, `main` after [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10), green CI
([51629066498](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066498), [51629066510](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066510)).

Measured on that commit on the owner's VM, 2026-12-24, with Rust 1.95.0:

- `cargo fmt --all --check` differs in five files:
  `crates/tacosgpu-bench/src/main.rs`, `crates/tacosgpu-core/src/matrix.rs`,
  `crates/tacosgpu-core/src/memory/ledger.rs`, `crates/tacosgpu-core/src/q1.rs`
  and `crates/tacosgpu-core/tests/bdd.rs`.
- `cargo clippy --workspace --all-targets` gives no warning.
- The workspace declares `rust-version = "1.81"`. The tests pass with 1.81.0
  on the VM. No CI job uses that version: the runners have 1.100.1.
- Three code files are over 200 lines and held at their length by
  [check_layout.py](../../../scripts/check_layout.py): `matrix.rs` (258),
  `research/edge/lab.rs` (239) and `research/edge/model_probe.py` (267).

Nothing in CI checks formatting, lints or the declared minimum version: each
was checked by hand on one machine.

## Inputs

- [rustfmt.toml](../../../rustfmt.toml), [ci.yml](../../../.github/workflows/ci.yml),
  [check_layout.py](../../../scripts/check_layout.py) and [its test](../../../scripts/tests/test_layout.py).
- The synthetic kernels, `matrix.rs` at the baseline and now the folder [matrix/](../../../crates/tacosgpu-core/src/matrix/), with
  their scenarios Q01 to Q10 in [quantization.feature](../../../features/quantization.feature).
- [Engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md).

## Scope

One slice: the three checks run in CI, and the Rust code of the workspace
passes them. No behaviour changes.

1. A job `lint` in "Core correctness", on Linux x86-64:
   `cargo fmt --all --check`, then
   `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`.
2. A job `minimum-rust`: it installs the toolchain 1.81.0, the declared
   minimum, and runs `cargo +1.81.0 test --workspace --locked --offline`.
3. The checks come first and the fixes after, in separate commits, as the
   TODO asks. The commit that only adds the jobs is pushed alone: its run
   must fail on formatting, on a runner, before anything is fixed.
4. `matrix.rs` becomes a folder of short files, as the GGUF reader and the
   memory code are. The code is moved, not rewritten: the only edits are the
   visibility of what the files now share, the `use` lines and the headers of
   the `impl` blocks. Its entry in `check_layout.py` is removed.
5. The older Rust files are formatted by `rustfmt` with the repository's
   `rustfmt.toml`. The commit holds the output of the tool and nothing else.
6. Whatever Clippy 1.100.1 reports on the runner and 1.95.0 did not is fixed
   in its own commit, one kind of warning at a time.

`matrix.rs` is formatted and split in the same slice for a reason: formatted
as it is, it grows beyond the 258 lines that the layout check holds it at.

## Acceptance

No scenario changes status: the registry stays at 32 mapped tests and 12
future scenarios. The proofs are mechanical.

| Claim | Proof |
|---|---|
| The format check fails on unformatted code | the run of the commit that only adds the jobs: `lint` fails and names the files; the other jobs pass |
| The lint check can fail | in a scratch copy, one deliberate Clippy warning makes the same command exit non-zero |
| The minimum-version check can fail | in a scratch copy, a call that exists only since Rust 1.82 fails with 1.81.0 and passes with the current toolchain |
| The split moves code and changes nothing else | every line of the old file is found in exactly one new file, apart from a visibility keyword; the added lines are module documentation, `use` lines and `impl` headers |
| The format commit is the output of the tool | `cargo fmt --all` run on its parent gives exactly its tree |
| Behaviour is unchanged | the same tests pass, the public names of the crate are the same, the benchmark smoke still reports `"equal":true` |
| All of it holds on the targets | "Core correctness" green on x86-64, native ARM64 and WASM32, with the two new jobs; "Real model import" green, since `q1.rs` and the memory folder are touched by the formatter |
| Layout | `check_layout.py`: no Rust file of the workspace over 200 lines, two research files still held |

## Out of scope

- `research/edge/lab.rs` and `research/edge/model_probe.py`. They are the
  programs of a published study; their workflows run only on the branch
  `research/edge-q1` or on request, and a split must show the same data.
  This is the second slice of TG-003.
- Stricter lint groups, a `clippy.toml`, licence or advisory checks, test
  coverage, performance gates (TG-007).
- Any change to what the kernels compute, to the public interface of the
  crate or to the reference runtime.

## Dependencies

None added. The `minimum-rust` job downloads the 1.81.0 toolchain with
`rustup` at each run; `rustfmt` and Clippy come with the runner's toolchain.
