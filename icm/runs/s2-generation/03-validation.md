# TG-007 validation · 2026-12-27

Branch `feature/tg-007-generation` based on `5937a01` after #36. Baseline
at `99d2a16`, local tests only. No PR checks on this branch yet.
See the [protocol and repeatable commands](../../../docs/BENCHMARK.md).

## Local baseline

Ubuntu 26.04.1 x86-64, Linux 7.0.0-48-generic, Core Ultra 9 275HX,
32,504,786,944 bytes MemTotal. Rust/Cargo 1.93.1, Python 3.14.4, Node
24.15.0. Rust 1.81.0, cross targets, NDK, weights and run data outside Git.
`bash scripts/fetch_pinned_model.sh <external-directory>` verified all three
pins. Bonsai 1.7B Q1_0 revision `210a9e99f79cb184909d49595906526eb2b3dd9a`,
248,302,272 bytes, SHA-256
`3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.

All commands below passed. Cargo used `--locked --offline`.

- `python3 scripts/check_bdd.py` (112 mapped, 11 planned),
  `check_oracle.py` (signed/block, Q1_0 and GGUF), `check_icm.py`
  (23 work items), `check_layout.py`, `git diff --check 5937a01`.
  Ran scripts/tests/test_{bdd,layout,generation,workflow_paths,roadmap}.py
  individually. Ten benchmark tests and six roadmap tests.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`
  and the tiny-table Clippy job from [CI](../../../.github/workflows/ci.yml).
  `cargo test --workspace` on 1.93.1 and 1.81.0 each gave 111 passed, 16
  ignored, including doc tests. Tiny-table core suite on both gave 103
  passed, 11 ignored. `cargo test -p tacosgpu-bench --example verify_choices`
  gave three passes. Ignored model cases are separate below.
- `cargo build --workspace --release`, existing 64 × 129 binary and ternary
  microbenchmarks (five iterations) and pieces smoke runs. With both
  character tables, `cargo check -p tacosgpu-core --target wasm32-unknown-unknown`
  and `cargo test -p tacosgpu-core --target wasm32-wasip1` passed (103 passed,
  11 ignored each) using the Node runner and flags from CI. Both WASI pieces
  runs also passed. No browser claim.
- `cargo test --release -p tacosgpu-cli --test pinned -- --ignored --test-threads=1`
  passed all four cases (L03–05 and invalid input). GB01–03 passed offline.
  GB04 passed with `cargo test --release -p tacosgpu-bench --test generation -- --ignored`
  and deliberately failed without the environment variable. The worker
  refused an unenforced cap before reading the model, writing no JSON.
  The driver refused context 34 with quota 128 and a wrong-size file before
  device transfer.

## Physical OnePlus rehearsal

ADB 37.0.3 initially saw no device (MTP only), then one authorized USB
OnePlus CPH2747, SM8850, ARM64, Android 17 API 37. NDK r29 API 28 linker.
System MemTotal 11,683,991,552 bytes. The OS allowed `ulimit -v 3906250`.
Both trials read **4,000,000,000 bytes** from the process address limit.
An independent ADB read of the running worker's limits confirmed it.
No RAM reservation, cgroup or system-wide change. Battery at 41% on USB.
No ambient or energy measurement.

Same release worker SHA-256
`f7f278189255bdb3a22541b05b3c3e801059d88a74f857fd881073a6d89792b4`.
Single scalar CPU thread, F32 activations/KV, greedy, context 512, quota
128. A first interrupted attempt produced no result and was discarded.
The list ran directly with the worker built from the sources committed
as `ccc071b` and ADB snapshots around the process. The chat ran via
`--adb --cap-4gb --prompt-id chat-with-system` at `cf0132f`.
Transfer and cache state are outside the timed request. No assertion
about cold disk reads on the phone. One completed observation per case.

| Prompt | Input | Output | Stop | Load ms | TTFT ms | Prefill tok/s | Decode tok/s | Peak RSS bytes | Battery °C |
|---|---:|---:|---|---:|---:|---:|---:|---:|---|
| even-numbers | 15 | 128 | limit | 1576.38 | 27827.78 | 0.58283 | 0.47606 | 375222272 | 31.5 → 30.9 |
| chat-with-system | 33 | 1 | eos | 1626.90 | 58742.35 | 0.58256 | unavailable | 375394304 | 30.9 → 30.9 |

The 128 streamed IDs matched the worker packet exactly, 127 intervals
over 266.773803 s. Their SHA-256 (decimal IDs separated by one ASCII
space, no newline) was `d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4`.
The chat emitted 10331 (`Blue`) then EOS, which was excluded from output.
The list matched all eight recorded choices. At byte 93 (zero-based) the
decoded list skips 58, going from 56 to 60. The pinned tokenizer JSON
independently confirmed the omission. The offline scalar replay found
**zero differences over 128 choices**, including this wrong continuation.
Task accuracy and agreement with the engine are separate. No corpus-level
top-1 or KL claim.

## Linux protocol checks

At `a23119f`, the capped `code` fixture (eight in, three out, 512 slots)
gave IDs 264, 488, 293 and Limit on all nine trials. First load and three
warm-ups excluded. Five measured trials gave the following medians and
median absolute deviations.

| Metric | Median | MAD |
|---|---:|---:|
| Load ms | 811.18 | 6.69 |
| TTFT ms | 30614.05 | 32.50 |
| Prefill tok/s | 0.30101 | 0.00056 |
| Decode tok/s | 0.24692 | 0.00027 |
| VmHWM bytes | 373592064 | 4096 |

The first driver classified caches by run order. That did not prove
residency. The final exports leave both cache-specific fields empty for
this series. At `cf0132f` two more trials used a private copy and
`fincore`. Zero resident bytes before load gave 939.35 ms. The next
trial had 248,303,616 resident bytes (page rounded) and took 783.26 ms.
CPU package readings ranged from 80 to 100 °C across the Linux trials.
Other CPU validation jobs overlapped and some ran on efficiency cores.
These short samples exercise the protocol. Do not rank devices or claim
a speedup from them. No 30-minute endurance test was requested or run.

## Device checks and export audit

For USB, built the S13 binary via
`cargo test --release --locked --offline --target aarch64-linux-android -p tacosgpu-core --test model_logits --no-run`.
Pushed that test executable alongside the verified model. Passed its path
as TACOSGPU_BONSAI_GGUF on the device, with the same address-space cap
and `--include-ignored --nocapture --test-threads=1`. Five tests passed
in 238.57 s including S13 and S14. The [existing limits](../../../docs/LOGITS.md)
held on 3,488,387 + 5,156,746 scores at context 34. Maximum absolute
differences 2.861023e-6 and 5.722046e-6. All 57 winners agreed, no near
ties. These logit checks cover the two S12 cases, not the whole 128-ID
stream. ADB cleanup verified both temporary trial directories were gone.

Replayed the exported ID streams with [verify_choices](../../../docs/BENCHMARK.md#verify-the-choices)
at `99d2a16` using the pinned host model. All 128 list decisions and both
chat decisions (including EOS) matched. The earlier list replay before
extracting the comparison function was byte-identical. Checked each JSON
row against every CSV field for the two phone, nine comparison and two
cache trials. The early list packet used the same binary as chat and was
joined with its ADB readings after the run. Device exports include separate
oracle decision counts, different positions and the even-list check. Raw
measurements and model artifacts remain outside Git.

S13 also passed on Linux x86-64 via
`cargo test --release --locked --offline -p tacosgpu-core --test model_logits -- --ignored --nocapture --test-threads=1`.
The choices and scalar error lines were identical on Linux and Android.
S13 binaries were built before the test-only maximum was raised. Their
inputs stay at or below 34, with the longer path checked by the separate
replay. A01 still needs a physical 4 GB ARM64 device. The owner-requested
cap trial is complete. A sustained run and hosting CI remain outstanding.
