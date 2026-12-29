# TG-006 · README checks on 29 December 2026

Compared `83e1739` with `b409348` on Linux x86-64. No new device
benchmark, browser demo, release or change to model handling.

## Two callers of the pinned model

- Used Rust 1.81.0 for both examples. Built the CLI in a clean clone
  with `cargo build --release --locked --offline -p tacosgpu-cli`.
  The fetch script verified the three existing local files by digest.
  No fresh model download was required.
- The [first draft](02-implementation.md) failed on Cargo workspace
  inheritance. Starting in the parent directory fixed creation of
  `bonsai-client`. Checked the resulting manifest and source against
  the final [README](../../../README.md#generate-from-rust) code blocks.
  `cargo run --release --offline` built the separate consumer and used
  the existing CLI library. The source checkout stayed clean.
- Ran both callers with the [L03](../../../features/cli.feature)
  control, context 34 and eight output tokens. Both exited 0. Compared
  stdout byte for byte with the expected leading space, continuation
  and no trailing newline. Both reported `stop Limit` on stderr.
  Unsetting `TACOSGPU_BONSAI_GGUF` for the consumer produced a nonzero
  exit, a diagnostic naming the variable and no output on stdout.

## Reading paths and regression checks

- Parsed the page with Markdown-it and checked 123 local link and asset
  references including the quick start anchor used by existing guides.
  The six badge URLs returned SVG with the expected titles. The CI badge
  follows main. All six picture blocks and the browser build instructions
  match the base. All nine shell blocks passed `bash -n`.
- With details replaced by their summaries, a whitespace count of the
  rendered text went from 1,419 to 1,049 words. This approximates the
  initial reading length. It is not a browser layout measurement.
- `python3 research/baseline/summary.py` reproduced the OnePlus medians.
  The three baseline tests, three license tests and six roadmap tests
  passed. The parsed backlog and generated images match the baseline,
  including the published mobile and desktop assets at `86fc136`.
- The [validation baseline](../../03_validation/CONTEXT.md) passed
  with Rust 1.100.1, Python 3.14.4 and Node 24.15.0. ICM, BDD, oracles,
  layout, release build and wasm32 check passed. The workspace had 130
  passes and 23 ignored. WASI had 110 passes and 11 ignored.
