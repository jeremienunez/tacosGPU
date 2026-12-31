# The bound read in the file and `--set`, local checks · 2026-12-31

Run on the desk computer, Linux x86-64 (kernel 7.0.0-48), Rust 1.100.1, with nothing else
measuring on the machine. The code is that of `a3f8c8e`; the checks of the whole repository ran
again at `b77c1b3`, after the merge of `feature/tg-017-conjecture-tree`, which changes no file
under `crates/`.

## Seen failing first

On the tree of `fb05cfe`, the scenarios and their tests over the code of the baseline `eee60f7`:

| Test | Result |
| :--- | :--- |
| N06, N07 (`set_syntax`) | fail: `--set` is refused as an unknown argument |
| L01, L09 (changed expectation) | fail: the refusal cites `1..=2048` before the file is opened |
| N05 (`file_bound`, real 1.7B file) | fails: the plan at 32,768 is refused by `1..=2048` |
| L18 (`dense_unchanged`, real file) | fails: the refusal cites `1..=2048` |
| L19 (`dense_long_context`, real file) | fails: a context of 2,598 is refused |
| N08 (`test_literals.py`) | fails: the files of the 1.7B command are not watched |

## Results

| Command | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline` | 201 passed, 34 ignored (they need a model file) |
| `cargo test --locked --offline -p tacosgpu-bench --example prompt_scores` | pass |
| `cargo test --locked --offline -p tacosgpu-core --features tiny-character-table` | pass |
| `cargo build --workspace --release --locked --offline` | pass |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass, with the clippy of Rust 1.100.1 |
| the 49 `python3` steps of the hosted workflow, `check_conjectures.py` among them | pass |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | pass |
| `scripts/build_gpu.sh`, `node web/gpu/tests/module.mjs`, the `tiles` test under WASI | pass |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | pass |

On the real files, in release, one test at a time:

| Scenario | What ran | Result |
| :--- | :--- | :--- |
| N05 | the pinned 1.7B file and the hybrid files beside it: the plan at the declared length, a budget one byte short, one context more | pass |
| L15 | every recorded command of the 1.7B but the three refusals of the bound of before | pass, byte for byte |
| L18 | these three: two refusals that now cite 32,768, and a context of 2,049 that gives what an empty input gave | pass |
| L03, L04, L05, M11, M12 | the pinned tests of the 1.7B that the branch already had | pass |
| L19 | a prompt of 2,593 tokens in a context of 2,598 | no result: stopped after 26 minutes of one processor thread, on the owner's word |

For L19 the reference is llama.cpp at the pinned revision, built for the processor only, on the
same file. It adds four tokens, 220, 17, 15 and 16, and each leads the next candidate by 8.2 to
13.0, against a margin of 1.0 for a close choice. What the engine adds to that prompt is not
known: its run was stopped before it ended.

By hand on the real file: the plan at 32,768 asks for 7,897,910,456 bytes; 32,769 is refused
with `expected --context 1..=32768`; `--set context=4096 --set memory-plan=on` prints the plan
of 4,096; `--set contxt=4096` is refused with `--set: unknown setting`.

## Not run

- L19 on the new code. A generation past 2,048 positions is therefore not proven on the 1.7B
  file. The owner does not want that proof computed on a processor alone: it is owed on a GPU
  path. The test stays in the repository, ignored unless asked for, and fails on the baseline.
- The hosted runners: the branch is local by the owner's word.
- An ARM64 build and a phone. The change is in the arguments and in one more read of the
  directory; the kernels are untouched.
- The minimum Rust version of the workspace, which the hosted lint step installs.
- A generation at the declared length of 32,768 tokens: its plan asks for 7.9 GB.

## Limits

One machine, one run of each command.
