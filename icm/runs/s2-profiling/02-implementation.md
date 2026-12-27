# TG-007 · Host-only profile

The [native profile](../../../crates/tacosgpu-bench/src/bin/profile/main.rs)
uses the CLI's new borrowed weight accessor. The [measured replay](../../../crates/tacosgpu-bench/src/bin/profile/measure.rs)
calls existing core operators with separately timed GEMVs and attention.
It uses one fixed-size working row. Each repetition clears the current key,
value and scratch, then compares every state and new K/V word to the
production result. [JSON output](../../../crates/tacosgpu-bench/src/bin/profile/report.rs)
reports raw nanoseconds, named component sizes and optional process VmHWM.
The core and the normal generation route have no timers added.

GB05 checks invalid arguments and missing pin, GB06 the real 32-token
run. The [model workflow](../../../.github/workflows/model.yml) runs
GB04 and GB06 serially. Time the 512-token workload manually. Run the
stage baseline, `python3 scripts/tests/test_workflow_paths.py` and
`cargo test --release --locked --offline -p tacosgpu-bench --test generation -- --ignored bdd_gb06`.
Use the pinned file via TACOSGPU_BONSAI_GGUF outside Git.

[CSV summary](../../../scripts/profile_summary.py) verifies the two pinned
reports, keeps the five measured replicates and aggregates per-row sums
of projections before computing median and median absolute deviation.
The offline tests reject changes in column order, count, component sizes,
machine architecture and reference fields.
