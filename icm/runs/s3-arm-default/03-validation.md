# TG-008 native engine · 2026-12-27

The owner merged [#40](https://github.com/jeremienunez/tacosGPU/pull/40)
as `5fccffa`. Its [core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/52147789659)
and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52147789665)
passed. The prior lab and the new integrated build have separate evidence.
The integration is local on `feature/tg-008-arm-default`.

## Commands and provenance

Build the unmodified workspace at `7fa9a3d` with the public Android
linker settings in the [guide](../../../docs/BENCHMARK.md#arm64-and-a01).

```sh
cargo build --release --locked --offline --target aarch64-linux-android \
  -p tacosgpu-cli -p tacosgpu-bench --bin tacosgpu --bin generation
```

Android NDK r29 API 28, Rust 1.93.1. Host and ADB SHA-256 verified
for the two release executables and the pinned model.

| File | SHA-256 |
|---|---|
| tacosgpu | `52af75ac4f9887b902b5e985727bb3b8bb98fcc280c2b7fc90a3ac491ee1f9bd` |
| generation | `4f469c9aa8b2d8958e80f9987281028d78abdc042ef324f8115d26405bf8f208` |
| Bonsai 1.7B Q1_0 | `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3` |

The [test-only score audit](../../../crates/tacosgpu-cli/src/engine/pinned.rs)
in `1804d0f` added no production code. Both rebuilt Android ELF files
had different full hashes but byte-identical .text sections, checked
with NDK llvm-objcopy. llvm-objdump found NEON fmul (4 × F32), fcvtl,
fcvtl2 and fadd (2 × F64) inside gemv_f32_panel4 in both timed executables.
`4244ae7` added derived rates to Python and the exports were independently
rechecked with that code. No experiment flag or temporary source patch.

## Physical device

USB OnePlus CPH2747 SM8850, Android 17, 11,683,991,552 bytes of MemTotal,
battery powered with USB attached. ADB shell applied `ulimit -v 3906250`
before each process and `taskset f0` for the controlled trials. The four
allowed CPUs were 4–7. The 4,000,000,000-byte address limit includes
virtual mappings. The physical A01 requirement remains open.

The real text executable ran with `--context 512 --max-new-tokens 128
--trace-ids`. The unformatted public list input from prompts.json had no
added newline. No `--threads` argument. Observed four threads, 128 IDs
and Limit, all matching the previous independent replay. The known
omission of 58 remains. The explicit `--threads 4 --chat --system-file`
case produced exactly Blue, token 10331 and Eos. The EOS ID was excluded.

### Default dispatch measurements

The native `generation model 512 128` worker used the same list, address
limit, CPU set and TACOSGPU_CAP_4GB=1 without a thread option. Nine fresh
processes in sequence, first run and three warm-ups excluded. All nine
selected panel4, observed four threads, created and joined exactly three
helpers, and recorded 28,028 block and 128 head projections. All packets
and stderr traces reproduced the 128 IDs. The 8-ID fixture only covers
the prefix. Disk residency unknown. The five timed passes gave 2.670,
2.648, 2.574, 2.656 and 2.718 decode tok/s.

| Metric | Median | Median absolute deviation |
|---|---:|---:|
| Decode tok/s, 127 intervals | 2.65577 | 0.01406 |
| Prefill tok/s, 15 IDs | 4.01190 | 0.01148 |
| Request tok/s after load | 2.46822 | 0.01047 |
| Including load, tok/s | 2.39600 | 0.01037 |
| Load ms | 1559.47 | 1.57 |
| Setup ms | 0.263 | 0.003 |
| TTFT ms | 4040.42 | 19.60 |
| Request ms | 51859.21 | 219.13 |
| Process peak RSS bytes | 375832576 | 32768 |

The driver clocks include worker startup in TTFT and joins in request
time. The earlier [laboratory result](../s3-thread-reuse/03-validation.md)
included startup in load. Median decode was 2.64123 there. The 0.55%
difference across campaigns is consistent with the earlier performance
and cannot establish a further speedup.

Across 172 active process samples, maximum reported CPU sensor 51.7 °C,
battery 29.8–30.8 °C, no observed process swap and thermal status zero.
This cannot rule out frequency changes. No energy measurement. All
nine JSON packets, CSV rows, rates, medians and helper counts were
cross-checked. No default-path or numerical claim for other models.

## Score replay, controls and tests

The pinned engine test at `1804d0f` compared all 19,413,632 F32 values
by the [recorded digest procedure](../../../docs/NATIVE.md#correctness),
plus the digest of all 128 output IDs. It passed on x86-64 and on the
physical OnePlus. This is separate from the timing series. Rust's test
runner adds one coordinator thread to the four-thread computation.
The uninstrumented CLI and generation processes each had four live threads
at peak, including the caller.

Built native Android tests with `cargo test --release --no-run --target
aarch64-linux-android` for the core projection and q1_panel suites and the
CLI library. Ran each with the same cap and affinity and one test thread.
Two core projection and two Q1 tests passed. The first host invocation of
the Android CLI audit ended with status 143 and no result. Its cause is
unknown. Rerunning the same test binary against the same staged file with
`--include-ignored --test-threads=1` passed all five tests in 53.38 s,
including helper shutdown, partial startup and all score fingerprints.

Additional checks with the rebuilt release files on the phone:

- `tacosgpu --threads 4` on code returned IDs 264, 488, 293 and Limit.
  `generation --threads 1` produced those IDs, the scalar kernel, one
  thread and zero helper starts or joins.
- `python3 scripts/benchmark_generation.py --adb --cap-4gb --threads 4
  --prompt-id chat-with-system --output <new-directory>` exercised the
  actual deployment and export driver. It verified 6,664 block products,
  two score rows, three starts, three joins, one output ID, EOS and
  unavailable decode rate. The launcher's local Linux four-thread code
  trial also passed. Both USB staging directories were verified removed.

## Local validation

Ubuntu x86-64 with Python 3.14.4, Node 24.15.0, Rust 1.93.1 and 1.81.0.
Cargo commands used --locked --offline. L06 first failed on #40.
GB08 initially accepted an unrelated argument rejection. Requiring a
specific diagnostic and valid thread counts made the old worker fail.
The first native Python tests failed before reporting was implemented.
All new checks subsequently passed.

- `cargo test --workspace` on both toolchains after adding the audit
  gave 123 passed and 20 ignored each. Before that test-only change the
  same suites gave 123 passed and 19 ignored. Core with the tiny table
  passed on both. Release workspace build, rustfmt, Clippy on all targets
  with warnings denied, tiny-table Clippy and the benchmark examples
  passed. The three existing kernel and pieces smoke commands passed.
- Native generation tests GB04, 06, 07 and 09 passed on the pinned model.
  The four pinned CLI tests including L03–05 passed. Run both suites with
  `--release -- --ignored --test-threads=1`. The library's additional
  pinned score check passed separately. The public workflow now includes
  the new test on its two Linux runners. No remote run for this branch.
- `cargo check -p tacosgpu-core --target wasm32-unknown-unknown` and
  `cargo test -p tacosgpu-core --target wasm32-wasip1` passed with both
  character tables, 107 passed and 11 ignored on each WASI run.
- BDD registry, ICM, layout, independent Python oracles, generation,
  native execution (six tests), workflow paths, serial test commands and
  roadmap tests passed. Reprocessing the previous thread-reuse campaign
  produced a byte-identical summary. Weights and raw trials remain outside Git.
