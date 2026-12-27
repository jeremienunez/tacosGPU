# TG-010 · Local checks on 2026-12-27

Tested `c52116e` (code `2f0e542`) on Linux x86-64, Rust 1.93.1,
Node 24.15.0, TypeScript 5.8.3, headless Chrome 159.0.8154.112 with
Playwright 1.63.0-alpha-2026-08-05. No remote CI result claimed.

## Rust and mappings

The [validation baseline](../../03_validation/CONTEXT.md) passed.
`python3 scripts/check_bdd.py` found 121 mapped tests and 11 planned.
The oracle, layout, ICM, workflow paths and BDD checker regression
tests passed. The core stays dependency-free and forbids unsafe code.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo +1.81.0 test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
export CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs"
cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
cargo test --locked --offline -p tacosgpu-web --target wasm32-wasip1 --test worker
RUSTFLAGS="-C target-feature=+simd128" cargo test --release --locked --offline \
  -p tacosgpu-core --target wasm32-wasip1 --test q1_panel
cargo test --release --locked --offline -p tacosgpu-web --test worker -- --include-ignored
```

All commands exited zero. Workspace tests on each host compiler had
124 passes and 21 ignored. WASI core had 107 passes and 11 ignored,
[W06](../../../features/worker.feature) passed on WASI with the model
test ignored. Q15 and Q16 passed with SIMD128 enabled, including
word-for-word results against the scalar loop, all 256 masks,
tails, rounding and typed errors. With `TACOSGPU_BONSAI_GGUF` set
to the [pinned file](../../../docs/MODEL.md), both web crate tests
passed on the host. The extra test generated token 25 for the public
one-token prompt and refused an oversized encoded prompt.

### Native Android cross-check

The coordinator compiled `25e4cf6` using Rust 1.93.1 and NDK r29 API 28
and checked transferred SHA-256 values before execution on the USB
OnePlus CPH2747 SM8850, Android 17. Subsequent Rust changes are guarded
by wasm32-unknown-unknown cfg. The coordinator's two captured device logs
confirmed the normal and ignored tests on separate runs. Temporary files
were removed.

```sh
cargo test --release --locked --offline --target aarch64-linux-android \
  -p tacosgpu-core --test q1_panel --no-run
cargo test --release --locked --offline --target aarch64-linux-android \
  -p tacosgpu-web --test worker --no-run
```

Native test binaries with `--test-threads=1` passed Q15, Q16 and W06.
The worker binary with the real local GGUF and
`--ignored --nocapture --test-threads=1` also passed
`pinned_plain_prompt`. These checks cover native code only.

## Browser

Run the [build and test commands](../../../docs/WEB.md#reproduce-the-checks).
The bundle tests passed on builds with 512, 384 and 128 MiB maximum
linear memory. Eight malformed overrides failed with exit 2. At 128 MiB
both real WASM binaries returned a refused reservation for the full model.
The small copy test used a substituted module to assert automatic scalar
fallback and sequential reads of 1 MiB, 1 MiB and 17 bytes.
The strict TypeScript example compiled.

The [browser test](../../../web/tests/browser.mjs) initially stopped on
loopback because disabling the GPU left the WebGPU API visible. Switching
to a test hostname resolved only to the loopback server exercised a
non-secure origin. The test confirmed that both the page and its worker
lacked navigator.gpu. This tests browser behavior with no WebGPU API.

With both the default ceiling and
`TACOSGPU_WEB_MEMORY_BYTES=402653184` the browser passed the following checks.

- An interrupted load rejected with Cancelled. The next load admitted
  only the local 248,302,272-byte file with its pinned SHA-256.
- After setting the browser context offline, overlapping requests
  returned Busy and invalid inputs were refused. On a 15-token prompt,
  SIMD streamed all eight [even-numbers](../../../fixtures/bonsai-1.7b/reference_outputs.tsv)
  IDs exactly, stopped at the limit and reconstructed the expected text.
  The page timer advanced between first and last token.
- An independent request was cancelled after token 25. No later ID
  appeared, subsequent generation reported Disposed, and the browser
  observed worker closure. No new request appeared in the browser's
  request events for the offline interval.
- After reconnecting, a fresh explicitly scalar worker returned token 25
  and the expected character. A 384-token input then triggered the
  prefill notification. Aborting 50 ms later produced Cancelled, zero
  emitted tokens and observed worker closure.
- Changing one model byte without changing file size produced InvalidModel.

### Served size

`node scripts/web_size.mjs` counted the client, dedicated worker and
one binary. Files were compressed separately. Model bytes, declarations
and application UI are excluded.

| Selected CPU path | Raw bytes | gzip bytes | Brotli bytes |
|---|---:|---:|---:|
| SIMD128 | 135294 | 53545 | 44192 |
| Scalar | 134327 | 53043 | 43659 |

NDK llvm-objdump on the default WASM files found f32x4.mul,
f64x2.promote_low_f32x4 and f64x2.add in the SIMD build, none of
those operations in the scalar build.

### Limits

No physical mobile browser, Safari, engine without SIMD, GPU device loss,
throughput estimate, peak browser RSS or cancellation percentile. The
short browser samples establish exact IDs on their covered prefixes only.
W01, W04 and W05 remain planned. Browser automation is an optional local
check. CI configuration adds model-free checks only.
