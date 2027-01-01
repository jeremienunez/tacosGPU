# The setting `backend`, checked

Run on 2027-01-01 on the desk computer, Linux x86-64, Node 24.15.0, at `7f8114e`. Every command of
the hosted checks that this change can touch was replayed there.

| What ran | Result |
| :--- | :--- |
| the Python checks and their tests, the records of `fixtures` | pass |
| the workspace, with Rust 1.100.1 then 1.81.0 | 326 tests pass with each |
| the core with the tiny table of characters | 167 tests pass |
| `cargo fmt`, Clippy with warnings as errors, both tables | pass |
| the web module, its limits, the page alone, the home page, the prompt studies | 49, 43, 8, 60 and 49 tests pass |
| the plan of a card and the web module in 32-bit WebAssembly | 1 and 36 tests pass |

On the pinned 1.7B file, in a release build:

| Test | Result |
| :--- | :--- |
| [dense_unchanged.rs](../../../crates/tacosgpu-cli/tests/dense_unchanged.rs) | 2 pass: every recorded command of this file gives the output that it gave |
| [pinned.rs](../../../crates/tacosgpu-cli/tests/pinned.rs) | 5 pass |
| [dense_reads.rs](../../../crates/tacosgpu-cli/tests/dense_reads.rs), [allocation.rs](../../../crates/tacosgpu-cli/tests/allocation.rs) | 1 and 1 pass |
| [file_bound.rs](../../../crates/tacosgpu-cli/tests/file_bound.rs) | 3 pass, on this file alone |

W103 is [usual_build.rs](../../../crates/tacosgpu-cli/tests/usual_build.rs) for the program and
[test_dependencies.py](../../../scripts/tests/test_dependencies.py) for the repository.

Not run: the published hybrid files, whose path only asks for the setting before it opens a file; a
phone; a hosted machine, which the pull request will show, ARM64 with it.
