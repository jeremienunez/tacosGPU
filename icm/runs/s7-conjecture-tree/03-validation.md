# The tree of conjectures as a check, local checks · 2026-12-31

Run on the desk computer, Linux x86-64. The Python part ran at `74104f2`, on one core at the
lowest priority while a bench campaign held the machine. The Rust part ran at `0380976`, once
the campaign had stopped: rustc 1.93.1, twelve jobs at the lowest priority. Between the two
revisions only records and status pages changed. Nothing is pushed: no hosted runner has run
this branch.

| Checked | Command or trial | Result |
| --- | --- | --- |
| The check on the branch | `python3 scripts/check_conjectures.py` | Passed: 65 leaves follow the record, root contested, 4 scenarios linked, 3 trial rules kept |
| CJ01 to CJ06 | `python3 scripts/tests/test_conjectures.py`, Python 3.10.21, 3.11.16 and 3.14.4 | 18 tests passed under each |
| The verdicts and the cutting | the four test files of the study, same three versions | 7, 6, 7 and 12 tests passed under each |
| The verdicts did not move | `verdicts.csv` against the baseline's | Byte for byte the same; the computed tree gains the lines of the two new fields |
| Each test fails for its reason | 19 faults planted one at a time | 19 caught, after one test was added |
| W03 given as passed in the real matrix | first word of its status changed, then undone | Failed with two lines: W3c is contested, D2 is untested |
| A leaf without what it forbids | `forbids` removed from N8, then undone | Failed with one line that names N8 |
| A refuted claim put back in weight | `bears` of N4b set to true, then undone | Failed: the root is refuted by N4b, and the two files are out of date |
| The registry, the records, the layout, the README | `check_bdd.py`, `check_icm.py`, `check_layout.py`, `readme_facts.py`, `test_bdd.py`, `test_layout.py`, `test_readme.py` | Passed: 253 scenarios of which 60 planned, 468 code files, 57 facts |
| The oracles | `python3 scripts/check_oracle.py` | Passed: 65,536 FP16 encodings, two projection fixtures, the GGUF reference fixture |
| The Rust tests | `cargo test --workspace --locked --offline` | Passed: 199 tests in 75 binaries, none failed, 31 ignored by their own attribute |
| The release build | `cargo build --workspace --release --locked --offline` | Passed: the five crates, no warning |
| The format | `cargo fmt --all -- --check` | Passed |
| Two more test steps of the workflow | `cargo test --locked --offline -p tacosgpu-bench --example prompt_scores`, `cargo test --locked --offline -p tacosgpu-core --features tiny-character-table` | Passed: 1 test, then 162 tests in 52 binaries with 14 ignored |
| The lint of the workflow | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Failed on this computer, on a line this branch does not touch: see below |

No line of `verdicts.csv` moved.

## The lint fails on this computer, on a line of `main`

`crates/tacosgpu-core/tests/hybrid_configuration.rs:74` asserts
`usize::BITS < 64 && name == "27b"`. Clippy 0.1.93, the stable toolchain of the desk
computer, refuses it as an assertion on a constant, and the command stops there. The line
came with `b81611a` and is the same on `main` at `2397380`. This branch changes no file of
the workspace: the four Rust files it adds are the lab of the Magnitude study, outside it.
The hosted lint job [passed on `main`](https://github.com/jeremienunez/tacosGPU/actions/runs/52844053910) at that revision, under clippy 0.1.100.
The failure is a difference of toolchain and not a change of this branch. It is not
corrected here: the line is outside the scope.

## Not run

- Both hosted runners, and Python 3.12, which they use.
- The WASM32 check and the WASI tests of the required baseline: no toolchain of the desk
  computer has the `wasm32-unknown-unknown` or the `wasm32-wasip1` target, and none was
  installed for this run.
- The other steps of the workflow: the minimum Rust version, the kernel runs of
  `tacosgpu-bench`, and the second lint command, the one with the character table.

## Hosted checks, after the merge

Pull request 72 carried this branch into `main` at `495a934`. Its
[seven hosted jobs](https://github.com/jeremienunez/tacosGPU/actions/runs/53000076855) passed: the
check, its tests and the four test files of the study on x86-64 and ARM64, the WASM32 check, the
WASI tests, the minimum Rust version and the lint. This answers the three points of the list
above, and the lint of the section before it.

The review of 2026-12-31 found three weaknesses in what a verdict may rest on. They are outside
CJ01 to CJ06, and corrected in [their own run](../s7-conjecture-evidence/03-validation.md).

## Limits

- The trials on the real files were made by hand and undone; the tests hold the same cases
  on small trees and on a copy.
- The limits of the [implementation record](02-implementation.md#known-limits) stand.
