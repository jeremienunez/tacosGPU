# Capped OnePlus trials · 2026-12-27

[Reproduction](../../../research/oneplus/README.md). Local feature
`feature/tg-007-generation` at `aa051b6`, laboratory tree generated from
`b7a4606`. Rust 1.93.1, Android NDK r29 API 28. ARM64 worker SHA-256
`4333c1eaec2fb097ad042b0575cf2a102c952b803c7a708c091f54143568a9d9`.
ADB 37.0.3, OnePlus CPH2747 SM8850 Android 17 on USB, 11,683,991,552 bytes
MemTotal. Same [verified Bonsai GGUF](../s2-generation/03-validation.md)
on host and device. One process and one response at a time.

## Observations

In launch order, 15:50:21–15:53:13 UTC. One sample per configuration,
same 15 input IDs, 8 output IDs, greedy, F32 activations/KV, pinned
even-numbers fixture. The last trial returns to 512 for the matched CPU
comparison. TTFT excludes load. Decode covers seven intervals.

| Threads | Slots | KV MiB | Load s | TTFT s | Prefill tok/s | Decode tok/s | VmHWM MiB | Max CPU sensor °C |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 512 | 112 | 1.573 | 27.829 | 0.583 | 0.478 | 358.03 | 46.3 |
| 2 | 512 | 112 | 1.561 | 24.155 | 0.669 | 0.575 | 358.11 | 47.1 |
| 2 | 1024 | 224 | 1.596 | 24.045 | 0.666 | 0.574 | 470.09 | 46.7 |
| 4 | 1024 | 224 | 1.593 | 9.788 | 1.660 | 1.335 | 470.34 | 47.1 |
| 4 | 2048 | 448 | 1.668 | 9.833 | 1.658 | 1.342 | 694.38 | 49.4 |
| 4 | 512 | 112 | 1.575 | 9.919 | 1.644 | 1.319 | 358.29 | 49.8 |

The six workers exited successfully. Every trace and report agreed on
IDs 220, 16, 17, 11, 220, 16, 19, 11 and Limit. All six JSON rows
matched the CSV fields. Observed the configured peak thread counts and
verified RLIMIT_AS 4,000,000,000 bytes. From 125 active samples about
1.5 s apart, peak sampled virtual size 3,042,721,792 bytes, no worker
swap, maximum reported GPU temperature 41.7 °C and skin 30.71 °C.
The battery finished each trial at 30.1 °C. All sampled thermal states
were zero. One dumpsys meminfo check per trial reported zero graphics
RSS for the worker. Android and other apps may still consume shared RAM.

At 512 slots the four-thread observation was 2.76 times the single-thread
decode rate. At four threads, reserving 2048 slots instead of 512 added
about 336 MiB for a 1.7% rate difference. No long prompt was evaluated
in this sweep. Scheduling, cache state, worker creation and temperature
were uncontrolled. No durable speedup or sustained-load claim.

## Independent follow-up on the same phone

After the sweep the parallel development branch
`feature/tg-007-profiling` supplied its separate one-thread block profiler.
Built the source at `6b8faa3` for aarch64-linux-android. Executable
SHA-256 `62d973a0c4de62db2c761dd67f4f6502b79d297dcaece9e06ca580e0cca1cb1e`.
Ran `profile 32` and `profile 512` with the same model and cap. The
profiler uses cycled fixture IDs, three warm-ups and five timed replays
of the last token in block zero. Every state and new K/V row was
bit-identical to the production path. Medians in milliseconds:

| Visible | Sum of seven projections | Attention |
|---:|---:|---:|
| 32 | 61.001251 | 0.138854 |
| 512 | 61.033645 | 3.193958 |

The 512-token projections represent 95.0% of those two measured groups.
Other operations and layers are excluded. Both tool exits and packets
were valid. One final status poll raced process exit after the address
limit had been verified. Reproduced the device and Linux CSV summaries
using the final branch script at `c14d22d`. Phone staging was removed.

## Local checks

On Ubuntu x86-64, Python 3.14.4, Rust 1.93.1 and Node 24.15.0, ran
`python3 scripts/check_bdd.py` (112 mapped, 11 planned),
`check_oracle.py`, `check_icm.py`, `check_layout.py` and `git diff --check`.
The [required Cargo checks](../../03_validation/CONTEXT.md) ran locked
and offline. Workspace tests 111 passed, 16 ignored. Release workspace
build, wasm32-unknown-unknown check and WASI tests (103 passed, 11 ignored)
passed. In the generated tree the dedicated stripe test, core library
Clippy with warnings denied and the Android release build passed.
The test exercised exact words for 1, 2, 3, 4, 5, 17 and 103 rows,
invalid lengths and rejected 8 threads. No production core change.
