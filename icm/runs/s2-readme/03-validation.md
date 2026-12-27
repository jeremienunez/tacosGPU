# TG-006 · README checks

Revision [be689f0](https://github.com/jeremienunez/tacosGPU/commit/be689f008bd430e2b0ecff39d5816f7eaa7966fd) on
`feature/tg-006-readme` builds on [70e3d5d](https://github.com/jeremienunez/tacosGPU/commit/70e3d5d577863ec8114ccbf280060a441ab1df0f).
Only Markdown, PNG and SVG files changed.

## Local checks

Linux x86-64, Python 3.13.5 in a read-only checkout with networking
disabled. Each command exited 0.

```sh
python3 scripts/check_bdd.py
python3 scripts/check_layout.py
python3 scripts/check_icm.py
python3 scripts/check_oracle.py
python3 scripts/tests/test_bdd.py
python3 scripts/tests/test_workflow_paths.py
python3 scripts/tests/test_model_text_commands.py
python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv
```

106 mapped tests and 11 planned scenarios. The layout check covered
184 code files. All 11 memory rows matched. The [pinned CLI tests](../../../crates/tacosgpu-cli/tests/pinned.rs)
and [reference IDs](../../../fixtures/bonsai-1.7b/reference_outputs.tsv)
agree with the L03 and L04 examples. `bash -n` accepted all six shell
blocks. The two cache capacities give 112 and 448 MiB. Adding the
248,302,272-byte file gives 348.8 and 684.8 MiB after rounding.
These figures exclude additional allocations.

## Page checks

A temporary local preview used Markdown-it, GitHub Markdown CSS and
Chromium with both colour schemes. At 390 and 600 px all four mobile
panels loaded. At 601 and 1,100 px all four desktop panels loaded.
The footer selected the contrasting logo in each theme. No horizontal
page overflow with details expanded. Local links and image paths
resolved, including the [CLI quick start](../../../README.md#quick-start-rust-181)
and page navigation.
The [GitHub preview](https://github.com/jeremienunez/tacosGPU/blob/be689f008bd430e2b0ecff39d5816f7eaa7966fd/README.md)
loaded all four desktop panels and the SVG wordmark. GitHub preserved
the five navigation anchors, the four mobile sources and the dark-mode
logo source. Narrow widths and dark mode were exercised locally.

## Continuous integration

All six [core jobs](https://github.com/jeremienunez/tacosGPU/actions/runs/52116961705)
passed at `be689f0`. The [x86-64](https://github.com/jeremienunez/tacosGPU/actions/runs/52116961705/job/161152708044)
and [ARM64](https://github.com/jeremienunez/tacosGPU/actions/runs/52116961705/job/161152708136)
Linux runners executed `cargo test --workspace --locked --offline` and
`cargo build --workspace --release --locked --offline`. The other jobs
checked formatting, Clippy, minimum Rust, the wasm32-unknown-unknown
build and the wasm32-wasip1 tests under Node. See the [workflow](../../../.github/workflows/ci.yml)
for the commands. Cargo was unavailable locally.

The [pinned-model runs](https://github.com/jeremienunez/tacosGPU/actions/runs/52114819763)
on the #33 merge cover the unmodified runtime. This documentation change
did not trigger another model run. No physical phone, GPU or browser
inference test was performed. S12 tolerances and A01 stay open.

## Sprint bar

[d0fc60a](https://github.com/jeremienunez/tacosGPU/commit/d0fc60a64ca95dbed9d81570216db4f9254631ec) adds
the S2 to S6 indicator to the README and TODO. Only Markdown and two
static SVGs changed. The local checks above and `git diff --check`
passed again. All eight preview configurations selected the expected
progress image, and its roadmap link resolved. The mobile bar has
shorter labels. The [PO](../../../docs/PO.md) sets the sprint target.

The GitHub preview and core job links above refer to the first
revision. The pull request checks cover the full change before merge.
