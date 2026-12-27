# TG-007 · Host profile validation, 2026-12-27

Local branch `feature/tg-007-profiling`, based on `690f9cb`. Ubuntu
x86-64 on Core Ultra 9 275HX, Rust 1.93.1 and Python 3.14.4.
Benchmark binary built from the source committed as `f824d34`.
Pinned Bonsai 1.7B Q1_0 GGUF verified by size and SHA-256 by the CLI.
Digest `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
The two real executions used one process each and the same release binary.

```sh
cargo build --release --locked --offline -p tacosgpu-bench --bin profile
for n in 32 512; do
  taskset -c 16 "$CARGO_TARGET_DIR/release/profile" "$n" > "$W/profile-$n.json"
done
python3 scripts/profile_summary.py "$W/profile-32.json" "$W/profile-512.json"
```

W and CARGO_TARGET_DIR were scratch locations. The two JSON reports and
the CSV summary are retained locally under artifacts/profile outside Git.
All three warm-ups and five timed replays per length agreed bit-for-bit
on 2,048 state, 1,024 key and 1,024 value words each. The largest observed
difference was zero. GB06 independently passed on 32 IDs. Missing model
path failed without writing stdout. CPU affinity 16 for both workload
processes. Other host tests were running concurrently on the long case.

| Visible tokens | Seven GEMV median ± MAD (ms) | Attention median ± MAD (ms) | KV bytes | Work bytes | Peak RSS bytes |
|---:|---:|---:|---:|---:|---:|
| 32 | 140.977566 ± 0.020378 | 0.099896 ± 0.001255 | 262144 | 91264 | 257196032 |
| 512 | 140.832399 ± 0.049541 | 1.855908 ± 0.073687 | 4194304 | 93184 | 259596288 |

Each length used 8,192 state bytes and 16,384 verification bytes.
The sampled component sizes describe one block. The independent RSS peak
includes the file, tokenizer, runtime and allocator. This initial run has
no alternative kernel, end-to-end inference, ARM or performance claim.

## Checks

All Cargo checks used `--locked --offline` where applicable. At `6b8faa3`,
workspace tests on Rust 1.93.1 and 1.81.0 passed (113 passed, 17 ignored
each). Release workspace build, Clippy on all targets with warnings denied,
format checks and GB06 via `cargo test --release -p tacosgpu-bench --test
generation -- --ignored bdd_gb06` passed. Core compiled for
wasm32-unknown-unknown and passed 103 tests with 11 ignored on
wasm32-wasip1 via Node 24.15.0 and scripts/wasi_runner.mjs.

At `0e7e471`, the summary and CSV tests were added and JSON writer
formatting changed. Python checks passed for the BDD registry (114 mapped,
11 planned), ICM, layout, independent oracles, profile summary (2 tests)
and workflow paths. No remote CI run. No runtime change to the core.
After those changes the Clippy, workspace, GB06 and release build checks
passed again. The final JSON and CSV were cross-checked against the five
sample rows per context, including sums and median absolute deviations.

## Branch synchronization · 2026-12-27

Merged the generation base `08c411b` from [#37](https://github.com/jeremienunez/tacosGPU/pull/37)
into the local profiler tip `c14d22d` as `9d70373`. Resolved the journal,
backlog and active pointer. Checked that every code, test, workflow and
scenario file in the profiler tree still matches `c14d22d`. Both parents
remain reachable. The 25 paths in the profiler diff match its original
scope. Both SVG previews are byte-identical across the two features and
all 44 task IDs and weights match main.

The first Clippy attempt reused a Cargo target directory across worktrees
and reported E0599 for the profiler-only `Model::weights` method. The method
was present in the checkout. Using a fresh CARGO_TARGET_DIR for profiling
resolved the failure without a source change. Workspace tests passed
(113 passed, 17 ignored), as did format, Clippy, release build, Python
generation, profile summary, workflow paths and roadmap tests, BDD (114
mapped, 11 planned), ICM, layout, independent oracles and whitespace.

The [separate OnePlus record](../s2-ramp/03-validation.md#independent-follow-up-on-the-same-phone)
also covers the profiler on ARM64. Its samples remain separate from host
measurements.
