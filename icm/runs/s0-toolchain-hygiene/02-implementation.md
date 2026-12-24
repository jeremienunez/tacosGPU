# TG-003 implementation — format, lint and minimum version in CI

Branch `feature/tg-003-toolchain-hygiene`, cut from `main` at `51a2846`.

## Changed

- [ci.yml](../../../.github/workflows/ci.yml), `c372fc8`: two jobs in "Core
  correctness". `lint` prints the versions of its tools, runs
  `cargo fmt --all --check`, then Clippy on every target with warnings as
  errors. The second step runs even when the first fails, so one push shows
  both. `minimum-rust` reads `rust-version` from the workspace manifest,
  installs that toolchain and runs the workspace tests with it.
- Kernel, `3b65f18`: the file `matrix.rs` (258 lines) becomes the folder
  [matrix/](../../../crates/tacosgpu-core/src/matrix/) of six files, and
  [mod.rs](../../../crates/tacosgpu-core/src/matrix/mod.rs) says what each
  holds. In the same commit [check_layout.py](../../../scripts/check_layout.py)
  stops holding the file at its length and the [context map](../../../CONTEXT.md)
  points to the folder.
- Format, `3fd0e9b`: `cargo fmt --all` on the workspace. Eight files change:
  the benchmark program, four files of the kernel folder, `memory/ledger.rs`,
  `q1.rs` and `tests/bdd.rs`.

No dependency is added. `Cargo.toml`, `Cargo.lock`, `rustfmt.toml` and
`lib.rs` are untouched: the crate exports the same names. The GGUF reader, the
scenarios, the fixtures and the scripts other than the layout check do not
change.

## The kernel folder

| File | Lines | Holds |
|---|---|---|
| `mod.rs` | 25 | the list of the files and the three re-exports |
| `format.rs` | 41 | `GROUP_SIZE`, `Format`, how one weight is read, `div_ceil` |
| `activation_block.rs` | 38 | `ActivationBlock`: 32 int8 activations as bit planes |
| `packed_matrix.rs` | 80 | `PackedMatrix`, its constructor, its dimensions and the validation of bytes and scales |
| `scalar_products.rs` | 74 | `gemv_f32` and `gemv_i8_reference` |
| `popcount_product.rs` | 65 | `gemv_i8_popcount` |

The line counts are those after formatting. At the split commit the last
three files held 74, 61 and 61 lines.

## Design

- **Checks first, fixes after.** The commit that adds the jobs was pushed
  alone, so that a runner showed the format check failing before any file
  was formatted. The split and the format are two further commits.
- **The declared version is read, not repeated.** `minimum-rust` takes the
  version from the line `rust-version` of the workspace manifest. The job
  and the manifest cannot disagree, and the step stops if the line is
  missing.
- **Moved, not rewritten.** The split was produced by a generator that copies
  ranges of lines of the old file. Fifteen items that the files now share
  gained `pub(super)`: the four fields of `PackedMatrix`, its methods
  `check_lengths`, `row` and `validate_i8`, the three methods of `Format`,
  the three of `ActivationBlock`, and the functions `div_ceil` and
  `scales_valid`. `pub(super)` reaches the folder and no further: what was
  private to the file is private to the folder.
- **One `impl` block per file.** The methods of `PackedMatrix` were in one
  block. They are now in three, one in each of the three files that hold them. Two
  headers `impl PackedMatrix<'_>` and their closing braces are the only lines
  of code added, with the `mod` and `use` lines.
- **Formatting is the tool's output.** No line was arranged by hand, before
  or after.

## Deviations from the scope

- The scope named the toolchain `1.81.0` in the job. The job reads `1.81`
  from the manifest instead, and `rustup` resolves it to 1.81.0.
- Point 6 of the scope planned a commit for whatever the Clippy of the
  runner would report. It reported nothing: there is no such commit.
- The format commit does not change spacing alone. In `scalar_products.rs`
  `rustfmt` removed the braces around a closure made of one expression. The
  seven other files differ by spaces, line breaks and trailing commas only.
- The generated documentation of `PackedMatrix` shows three `impl` blocks
  where it showed one. The methods, their signatures and their text are the
  same.

## Found on the way, left untouched

`cargo fmt --all` covers the two crates of the workspace. The Rust files of
the edge study, `research/edge/lab.rs` and `research/edge/replay.rs`, are
outside it: the new check does not see them, and both differ from what
`rustfmt` would write. They stay as they are in this slice, like the two
files over 200 lines that the scope left to a second one.
