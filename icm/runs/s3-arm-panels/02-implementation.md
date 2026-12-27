# TG-008 implementation

[Panel kernel](../../../crates/tacosgpu-core/src/q1_panel.rs) in `9ba6bc1`
uses four independent ordered sums. XOR toggles the sign of a negated
gain when a stored bit is set. The existing scalar method covers one to
three leftover rows. Callers explicitly select the path. No default
inference dispatch change. [Q15–16](../../../crates/tacosgpu-core/tests/q1_panel.rs)
check every sign byte, tails, widths up to 6144, rounding, overflow,
nonfinite inputs and length refusals.

The optional paired [profile](../../../crates/tacosgpu-bench/src/bin/profile/main.rs)
runs scalar and panel kernels in alternating order after one production
prefix. Output is written only once all compared words agree. GB07
checks the new packet. [CSV](../../../scripts/profile_summary.py)
checks both lengths and rejects partial pairs. Existing scalar-only
invocations keep their schema. Model CI includes the new kernel path
and the pinned profile test. Run the stage baseline and both profile
lengths with `--compare-panels` on a fixed ARM64 core.
