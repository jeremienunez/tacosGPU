# TG-009 · Session validation

Based on [#41](https://github.com/jeremienunez/tacosGPU/pull/41) at
`54329cd`. The [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52152225142),
[model](https://github.com/jeremienunez/tacosGPU/actions/runs/52152225116) and
[roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52152225018)
checks succeeded before the merge. All three passed on the merge commit too.
These runs cover the parent only. Local core revision `5c644bd`, native
revision `fdd232b`. The subsequent `5838b28` adds ICM records only.

## Host and portable checks

Linux x86-64, Rust 1.93.1 and 1.81.0, Node 24.15.0. Use a pinned model
from [MODEL.md](../../../docs/MODEL.md) in `TACOSGPU_BONSAI_GGUF`.

```sh
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo +1.81.0 test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
export CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs"
cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
cargo test --release --locked --offline -p tacosgpu-cli --test allocation -- --ignored --nocapture --test-threads=1
cargo test --release --locked --offline -p tacosgpu-cli --test pinned -- --ignored --test-threads=1
cargo test --release --locked --offline -p tacosgpu-bench --test generation -- --ignored --test-threads=1
```

The workspace passed 127 tests on each host compiler with 22 opt-in tests
ignored. WASI passed 110 with 11 ignored for each character table.
Tiny-table host checks, both Clippy configurations, wasm32 builds, release
build, formatting and BDD, layout, ICM and oracle checks passed. M09 and
M10 exercise invalid sizes, disjoint slices, an intact suffix, the combined
slice byte limit, cancellation before a second prompt token, a terminal
decode stop and fresh KV visibility. The 43 single-line Python checks in the core workflow also passed.
The four pinned generation and
profiling tests GB04, GB06, GB07 and GB09 passed.

## Physical ARM64

OnePlus CPH2747 SM8850, Android 17, USB. Rust 1.93.1, NDK r29, API 28.
With the linker from the [Android guide](../../../docs/BENCHMARK.md#arm64-and-a01),
build using these commands.

```sh
cargo test --locked --offline --target aarch64-linux-android -p tacosgpu-core --no-run
cargo build --release --locked --offline --target aarch64-linux-android -p tacosgpu-cli
cargo test --release --locked --offline --target aarch64-linux-android -p tacosgpu-cli --test allocation --no-run
```

The 34 core harnesses ran serially on the phone with `--test-threads=1`,
109 passed and 11 model-dependent tests were ignored. M09, M10 and the
combined length test passed. The CLI and allocation harness were also
built and transferred separately. SHA-256 verified before execution.

| Input | SHA-256 |
|---|---|
| GGUF | `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3` |
| Android CLI | `f2dcc2085cd7f06411bbcbb224627c748d09e0d0d80c08216d39fedb1ae55b57` |
| Android allocation test | `197fa64b334eef25fca43c2d7211ee872e6b833b4ab6cb9a7b25da8da9bdd378` |

## Pinned request results

M11 checks the plan against independent component sizes for one through
four threads. With only the pinned directory and a sparse zero payload,
a dry run succeeds, one byte short returns `InsufficientMemory`, and a
full budget reaches the SHA-256 failure. The original verified file
generates ID 25 and `Limit` from the one-token reference at both sizes.

On the phone, use `--threads 4 --memory-plan` and then the generation
form of the [CLI](../../../docs/CLI.md#check-a-budget) at each context
with the reported total and one byte less. The plans matched the host
byte for byte after JSON parsing. The lower budget returned code 1 with
the exact total and budget and empty stdout. The exact budget returned
ID 25 and `Limit`. Temporary Android files were removed.

| Context | Four-thread budget | F32 KV | Arena bytes per scalar session | Allocations / frees |
|---:|---:|---:|---:|---:|
| 512 | 375,565,856 | 117,440,512 | 118,148,564 | 10 / 10 |
| 2,048 | 733,797,920 | 469,762,048 | 470,476,244 | 10 / 10 |

M12 ran serially with `--ignored --nocapture --test-threads=1` and the
same pinned file on both hosts. A positive control allocated and released
64 bytes. Ten independent scalar requests per size each emitted ID 25
and stopped at the limit. No allocation or free was observed inside the
scalar loop. The four-thread cancellation cases joined three helpers after
one prompt token and after one generated token. The next request on that
arena emitted the expected token and joined its helpers.

Counts apply to the scalar calling thread with a loaded model. They do
not measure allocator overhead, stack or channel bytes, RSS, energy or
a cancellation percentile. F32 KV alone exceeds the 25% working-memory
target at context 512. A01, A02, paged Q8 KV and W05 remain open.

## Cross-branch experiment

A temporary export of `5838b28` applied the code, scripts, features and
workspace files of TG-010 `c52116e` relative to `54329cd`. This check
excluded the independent ICM records and made no change to either branch.
Combined native checks, the 125-test BDD mapping, SIMD128 WASI M09, M10,
Q15 and Q16, both WASM builds and the local Chromium test passed.

Chrome 159.0.8154.112 on Linux, headless, without WebGPU. After loading
the verified local file, disconnect the Playwright context, run the
15-token public list prompt through `loadBonsai` with `maxNewTokens` set
to 128, then run the public one-token prompt on the same worker. Both
completed with no additional request events. ID 25 was the second result.
For the first, the 128 decimal IDs joined with one ASCII space and no
newline gave SHA-256
`d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4`.
The emitted IDs and UTF-8 text matched the prior ARM64 CLI capture, including
the model skipping 58. This cross-check used the browser worker's own
allocation path. It does not establish a browser memory bound from the CLI
ledger, mobile performance or GPU execution.

The complete pinned CLI suite also passed on Linux, five tests run
serially including plain text, chat, context limits, budget admission
and invalid stdin. No synthetic measurements replace a device result.
