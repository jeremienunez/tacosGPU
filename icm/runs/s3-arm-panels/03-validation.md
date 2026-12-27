# TG-008 · OnePlus paired first-block measurements

2026-12-27, `feature/tg-008-arm-projections`, tested `6b3c294` from
`2373b9a`. OnePlus CPH2747 SM8850, Android 17 ARM64, USB attached,
battery 43%, one thread pinned to CPU 7 with `taskset 80`. Rust 1.93.1
release, Android NDK r29 API 28. No frequency lock. ADB polls every
two seconds confirmed CPU 7, one thread and the 4,000,000,000 byte
address limit. Android thermal status remained zero over 23 polls.
Battery readings ranged from 29.5 to 30.0 °C. No energy measurement.

- Worker SHA-256 `a19beb61b061882e6291c3088606c6b8f904d9212faacd1a41565a95c11adc06`.
- Bonsai 1.7B Q1_0 SHA-256 `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
- The [same prefix protocol](../../../docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
  cycles the 15 pinned even-numbers IDs. Each process evaluated one prefix
  once. Replays alternate scalar then panel, panel then scalar, for eight
  pairs. First three pairs excluded. All 32 replays across both lengths
  agreed with production on the 2,048 state words and two new K/V rows of
  1,024 words each. Each word had to be finite and bit-identical.
- Each observation sums the seven timed projections of the final token in
  block zero. Medians and median absolute deviations below are milliseconds.
  Ratios divide the two medians. Both kernels used the same worker, data,
  execution core, typed checks, normalization and attention code.

| Visible tokens | Scalar median ± MAD | Four rows median ± MAD | Scalar / four rows | K/V bytes | Working bytes | Process peak RSS bytes |
|---:|---:|---:|---:|---:|---:|---:|
| 32 | 80.417657 ± 0.402918 | 20.355052 ± 0.013281 | 3.951 | 262144 | 91264 | 259174400 |
| 512 | 80.393489 ± 0.206354 | 20.398125 ± 0.028489 | 3.941 | 4194304 | 93184 | 261328896 |

State and verification rows used 8,192 and 16,384 bytes. RSS is shared
by both variants within a process. Attention medians were 0.182032 and
0.182552 ms at 32, 4.164271 and 4.179167 ms at 512, respectively.
The ratio covers only these seven projections. This does not measure
the output head, other blocks, generation, energy or sustained behavior.
The alternating order still leaves one extra panel-first pair after
warm-up. Each run is a single short campaign. No cross-host comparison.

## Checks

All Cargo checks used `--locked --offline`. The two JSON packets from
`profile 32 --compare-panels` and `profile 512 --compare-panels` were
paired by `python3 scripts/profile_summary.py`. All 18 CSV rows, including
medians, dispersion and ratio, were recomputed independently from the
raw samples. Device files were removed. The NDK llvm-objdump output
for `gemv_f32_panel4` contains NEON `fmul` on four singles, widening
`fcvtl` / `fcvtl2` and ordered `fadd` on two doubles per half. This is
specific to the tested compiler and binary.

- Native Android ran both tests from `cargo test --release --no-run
  --target aarch64-linux-android -p tacosgpu-core --test q1_panel`.
  [Q15 and Q16](../../../crates/tacosgpu-core/tests/q1_panel.rs)
  passed there and on x86-64 and WASI.
- On Linux x86-64, workspace tests on Rust 1.93.1 and 1.81.0 each gave
  115 passed and 18 ignored. Release workspace build, format, Clippy on
  all targets with warnings denied and the pinned
  `cargo test --release -p tacosgpu-bench --test generation -- --ignored bdd_gb07_panel_pair`
  passed. The pinned test exercises 32 visible IDs. Both lengths ran
  on the actual Android phone.
- `cargo check -p tacosgpu-core --target wasm32-unknown-unknown` and
  `cargo test -p tacosgpu-core --target wasm32-wasip1` passed (105 passed,
  11 ignored, Node 24.15.0 with the repository WASI runner).
- Python BDD registry (117 mapped, 11 planned), ICM, layout, independent
  oracles, workflow path checks, three profile summary tests and
  `git diff --check 2373b9a` passed. No remote CI run for this branch.
