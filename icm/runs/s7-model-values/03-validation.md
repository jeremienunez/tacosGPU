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
| L19 (a test of the command line on the real file, since removed) | fails: a context of 2,598 is refused |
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

L19 is not part of these results. Its reference is llama.cpp at the pinned revision, built for the processor only, on the
same file. It adds four tokens, 220, 17, 15 and 16, and each leads the next candidate by 8.2 to
13.0, against a margin of 1.0 for a close choice. What the engine adds to that prompt is not
known: a run on one processor thread was stopped after 26 minutes, on the owner's word.

By hand on the real file: the plan at 32,768 asks for 7,897,910,456 bytes; 32,769 is refused
with `expected --context 1..=32768`; `--set context=4096 --set memory-plan=on` prints the plan
of 4,096; `--set contxt=4096` is refused with `--set: unknown setting`.

## Replay of the hosted workflow

Before the pull request, at `b69c134`: every `run` step of `ci.yml`, job by job, with the
environment of the workflow. The steps that install a tool are skipped; the tools were there.

| Job | Result |
| :--- | :--- |
| `test` | 59 steps pass; `cargo test --workspace`: 201 passed, 33 ignored (L19 has no test any more) |
| `lint` | pass, with the clippy of Rust 1.100.1 |
| `minimum-rust` | pass with cargo 1.81.0, both feature sets |
| `gpu-plan`, `wasm-check` | pass, the build and the tests of the standalone page included |
| `wasm-test` | pass: 162 tests of the core under `wasm32-wasip1` with each feature set, the web worker and the resident session |

## Not run

- L19. A generation past 2,048 positions is not proven on the 1.7B file. The owner does not
  want that proof computed on a processor alone: the scenario stays `@planned` and is owed on
  a GPU path.
- The hosted runners, before the pull request.
- An ARM64 build and a phone. The change is in the arguments and in one more read of the
  directory; the kernels are untouched.
- A generation at the declared length of 32,768 tokens: its plan asks for 7.9 GB.

## Limits

One machine, one run of each command.
