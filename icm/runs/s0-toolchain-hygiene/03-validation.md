# TG-003 validation — format, lint and minimum version in CI

Validated commit: `3fd0e9b`, the last one that changes code. The commits
after it hold documents and records only.

## The claims of the scope

| Claim | Proof | Result |
|---|---|---|
| The format check fails on unformatted code | [run 51629748381](https://github.com/jeremienunez/tacosGPU/actions/runs/51629748381) on `c372fc8`, the commit that only adds the jobs | `lint` failed at `cargo fmt --all --check` and named the five files of the baseline, with 4, 7, 1, 1 and 8 differences. Its Clippy step still ran and passed. The five other jobs passed |
| The lint check can fail | in a copy of the tree, a function that calls `clone` on a `u32` is added to the benchmark program | the command of the job exits with code 101 on `clippy::clone_on_copy` |
| The minimum-version check can fail | in a copy of the tree, a function that calls `Option::is_none_or`, stable since Rust 1.82, is added to the crate | `cargo +1.81.0 test --workspace --locked --offline` exits with code 101 on error E0658. The same tree passes with 1.95.0 |
| | the step that reads the version, on a manifest without the line `rust-version` | exits with code 1. On the real manifest it gives `1.81` |
| The split moves code and changes nothing else | the generator of the split, run again on `matrix.rs` of `main` | gives exactly the six files of `3b65f18`. Of the 258 lines of the old file, 242 are taken once each and the 16 left out are blank |
| | count of lines, old file against new files | the 238 non-blank lines are all found. 15 gained `pub(super)`. Added: 21 lines of module documentation, 5 `mod` lines, 11 `use` lines, 2 `impl` headers and their 2 closing braces |
| The format commit is the output of the tool | `cargo fmt --all` on `3b65f18` in a separate working tree | the tree obtained is `65d8a0c`, the tree of `3fd0e9b` |
| | the eight files compared with their parents once spaces, line breaks and trailing commas are set aside | seven are identical. `scalar_products.rs` differs by the braces of one closure, removed by the tool |
| Behaviour is unchanged | workspace tests before and after | the same 1 + 17 + 9 + 4 tests and the doctest pass; G01 and M08 stay ignored without their file |
| | generated documentation of the crate at `51a2846` and at `3fd0e9b`, text of every page | 61 pages on each side. 56 have the same text. 4 are redirections of the private module, now one folder deeper. The page of `PackedMatrix` lost nothing and gained two headers `impl PackedMatrix<'_>`; its 18 method anchors are the same |
| | benchmark smoke run | `"equal":true` for the binary and the ternary format, on x86-64 and ARM64 |
| All of it holds on the targets | "Core correctness" on `3fd0e9b`, [51631058231](https://github.com/jeremienunez/tacosGPU/actions/runs/51631058231) and [51631134146](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134146) | six jobs passed, details below |
| | "Real model import" on `3fd0e9b`, [51631134046](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134046) | passed on x86-64 and native ARM64, details below |
| Layout | `python3 scripts/check_layout.py` | 66 code files within 200 lines; 2 older files held at their length, tests exempt |

## What the logs say

Read in the log of run 51631134146, not taken from the green marks.

- `lint`: rustc and cargo 1.100.1, rustfmt 1.11.0-stable, clippy 0.1.100.
  The format check printed nothing and passed. Clippy checked both crates
  and finished without a warning.
- `minimum-rust`: `1.81-x86_64-unknown-linux-gnu installed - rustc 1.81.0`,
  then `cargo 1.81.0`. 1 + 17 + 9 + 4 tests and the doctest passed.
- `test`, x86-64 and native ARM64, rustc 1.100.1: "BDD registry: 32 mapped
  Rust tests, 12 future scenarios, 44 total.", "ICM structure OK", "File
  layout: 66 code files within 200 lines; 2 older files held at their length,
  tests exempt.", "Memory figures reproduced: 11 lines identical." Then
  1 + 17 + 9 + 4 tests and the doctest, the release build, and the two
  benchmark lines with `"equal":true`, `"arch":"x86_64"` on one runner and
  `"arch":"aarch64"` on the other.
- `wasm-test`, Node.js v22.23.5: 17 + 9 + 4 tests and the doctest as
  `wasm32-wasip1`. `wasm-check`: the crate compiles for
  `wasm32-unknown-unknown`.

In run 51631134046, on both runners: the three pinned files verified, "Reference
manifest reproduced: 348 lines identical.", `bdd_g01` failed without the
file then passed on it, "Memory figures reproduced: 11 lines identical.",
`bdd_m08_pinned_model_bytes` failed without the file then passed on it.

The files were formatted by rustfmt 1.9.0, the one of Rust 1.95.0. The
runner's rustfmt 1.11.0 accepts them unchanged.

## On the owner's VM

Linux x86-64, on `3fd0e9b`, two cores at low priority, once.

- The four repository checks, the check of the memory figures and the seven
  script tests passed.
- `cargo fmt --all --check` passed. Each of the 38 Rust files under `crates/`
  also passes `rustfmt --check` taken alone.
- `cargo test --workspace --locked --offline` with 1.95.0 and with 1.81.0:
  1 + 17 + 9 + 4 tests and the doctest.
- Clippy on all targets with warnings as errors: no warning.
- Release build; benchmark smoke with `"equal":true` for both formats; the
  crate compiles for `wasm32-unknown-unknown` and `wasm32-wasip1`.
- M08 failed without the file and passed on the pinned file in 0.32 s.

Not run there: the WASM32 tests, for lack of Node.js; G01, which reads the
whole 248 MB file; anything for ARM64, whose target is not installed. CI ran
the three.

## Limits

- No timing is compared. The smoke run shows equal results, not equal speed.
- `lint` covers the two crates of the workspace. `research/edge/lab.rs` and
  `research/edge/replay.rs` are outside it and differ from `rustfmt`.
- `lint` uses the toolchain of the runner. A later Rust release can add a
  lint or change the formatter and turn the job red on an unrelated change.
- `minimum-rust` runs on x86-64 only, and only the tests: it does not format
  or lint with 1.81.0.
- The two deliberate faults were tried by hand in a copy of the tree. They
  are not tests of the repository.

## After the merge, 2026-12-24

The owner merged [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12) into `main` as `6207280`. Its tree is the one of
`0903604`, the head that the pull request validated. On `main`, "Core
correctness" [51634521710](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521710) passed with its six jobs, `lint` and `minimum-rust`
included, and "Real model import" [51634521768](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521768) passed on both runners.

On `0903604`, before the merge: "Core correctness" [51631984666](https://github.com/jeremienunez/tacosGPU/actions/runs/51631984666) and
[51631991214](https://github.com/jeremienunez/tacosGPU/actions/runs/51631991214), and "Real model import" [51631991095](https://github.com/jeremienunez/tacosGPU/actions/runs/51631991095), all green. That commit adds
documents only.

The automatic reviewer of the repository did not review this pull request:
it answered that the review quota of the account was used up. No review
other than the owner's took place.
