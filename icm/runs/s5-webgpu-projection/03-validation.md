# TG-011 · Validation on 2026-12-27

Tested `610457b` (code `c47c1f3`) against base `6377911` on Linux
x86-64. The browser test loaded the local pinned file, selected the
[query tensor range](../../../fixtures/bonsai-1.7b/reference_directory.tsv)
and used the built WGSL kernel and WASM reference. All observations here
are local. No mobile or remote CI result is inferred.

## Gates

[W07](../../../features/gpu.feature) passed on the host and wasm32-wasip1.
With Rust 1.93.1 the workspace had 128 passed, 22 ignored and no failure.
The core WASI suite had 110 passed and 11 ignored. Rust 1.81.0 passed the
same host suite in a separate target directory. The registry reported
125 mapped Rust tests and 11 planned. The oracle, formatting, Clippy,
workflow path, BDD regression, layout and ICM checks passed.

```sh
python3 scripts/check_bdd.py
python3 scripts/tests/test_bdd.py
python3 scripts/tests/test_workflow_paths.py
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
cargo test --locked --offline -p tacosgpu-gpu --target wasm32-wasip1 --test tiles
scripts/build_gpu.sh
node web/gpu/tests/module.mjs
tsc --strict --noEmit --target es2022 --module nodenext web/gpu/tests/api.mts
```

All six Node 24.15.0 tests passed with the built WASM. TypeScript 5.8.3
checked the declaration against the positive and negative use cases.
Rust 1.100.1 also passed W07 on host and WASI, the WASM build, Node
tests, formatting, host workspace Clippy, targeted wasm32 Clippy and
the physical GPU test. The candidate CI job runs model-free checks only.

## Browser evidence

Chrome 159.0.8154.112, Playwright 1.63.0-alpha-2026-08-05.
The initial probe could not launch with a long temporary profile path.
A short temporary path worked. The default headless probe exposed no
adapter, and other headless probes returned SwiftShader. A headed
instance on an isolated X display with Vulkan selected the NVIDIA
GeForce RTX 5070 Ti Laptop GPU, driver 595.112.07. Each of the six
adapter selections on this path reported vendor `nvidia`, architecture
`blackwell`, fallback `false`. Neither subgroups nor shader-f16 was
enabled on any device used for these tests.

Reproduce with a local Playwright installation, Chrome executable and
`TACOSGPU_BONSAI_GGUF` set to the pinned file. Use the relevant Vulkan
driver path on the test host. The second command is a separate software
control, restricted to an isolated local test browser.

```sh
export CHROME=/usr/bin/google-chrome
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/nvidia_icd.json
export VK_ICD_FILENAMES="$VK_DRIVER_FILES"
export __NV_PRIME_RENDER_OFFLOAD=1 __VK_LAYER_NV_optimus=NVIDIA_only __GLX_VENDOR_LIBRARY_NAME=nvidia
HEADED=1 REQUIRE_HARDWARE=1 CHROME_ARGS='["--enable-gpu","--enable-features=Vulkan","--use-angle=vulkan"]' \
  xvfb-run -a node web/gpu/tests/browser.mjs
unset VK_DRIVER_FILES VK_ICD_FILENAMES __NV_PRIME_RENDER_OFFLOAD __VK_LAYER_NV_optimus __GLX_VENDOR_LIBRARY_NAME
CHROME_ARGS='["--enable-unsafe-webgpu","--use-angle=swiftshader"]' node web/gpu/tests/browser.mjs
```

The [test](../../../web/gpu/tests/browser.mjs) verifies the full file
digest `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
It selects `blk.0.attn_q.weight` at byte 50,527,424 for 589,824 bytes.
The F32 input is `sin((i+1)*0.0731)` rounded to F32 for columns 0 to
2,047. All 2,048 outputs were nonzero. Against the Rust scalar replay,
every difference satisfied `abs(error) <= 0.0002 + 0.00002 * abs(reference)`.

| Execution path | WASM compiler | Maximum absolute error | Rows checked |
|---|---|---:|---:|
| NVIDIA Blackwell | Rust 1.93.1 | 9.5367431640625e-7 | 2,048 |
| NVIDIA Blackwell | Rust 1.100.1 | 9.5367431640625e-7 | 2,048 |
| SwiftShader, software | Rust 1.93.1 | 7.152557373046875e-7 | 2,048 |

The 65,536-byte budget admitted 193 rows at a time. Requested buffers
totaled 65,320 bytes (55,584 packed, 8,192 input, 772 output and 772
readback). Ten full tiles and a final 118-row tile consumed the tensor.
This arithmetic covers the four buffers, excluding driver and host memory.

## Adversarial cases and bounds

- The small exact cases covered columns 0, 7, 8 and 127, both scale
  alignments, multiple blocks, all 256 masks with bit-distinct inputs,
  signed zeros, negative, subnormal and maximum finite scales.
- A 592-byte limit forced 3 + 2 rows of the five-row payload. Calling
  `GPUDevice.destroy()` before the second upload produced `DeviceLost`.
  Source reads began at bytes 0, 54, 0, 54. The full scalar replay
  returned the expected five results. This was an induced loss.
- An exhaustive Rust search covered combinations of binding, budget,
  dispatch and tile sizes. The exact minimum of 540 bytes passed and
  539 was refused. Node tests exercised invalid input, bad scales on
  later tiles, short reads, missing adapters and simulated insufficient
  device limits. Simulations do not establish hardware behavior.

The module alone used 37,725 bytes raw, 16,020 gzip and 13,546 Brotli
with Rust 1.93.1. Rust 1.100.1 yielded 37,926, 15,088 and 12,892 bytes.
Node's zlib defaults compressed index.mjs, device.mjs, projection.wasm
and q1.wgsl individually before summing. The full worker, model weights
and user interface are excluded. There is no inference performance
claim, full-model equivalence or W02/W05 completion.

## Main integration after #43

At `72349a5` the workspace includes both web crates. No production code
of either module changed during integration. The first local invocation
found no rustfmt component in the isolated 1.93.1 toolchain. Rerunning
formatting and Clippy on the installed 1.100.1 toolchain passed. The
registry counted 126 mapped tests and 11 planned. Both Rust 1.93.1 and
1.81.0 passed 129 workspace tests with 23 opt-in tests ignored. The WASI
core passed 110 with 11 ignored. W07 passed on host and WASI.

Repeated the release build, TS declarations, model-free Node checks,
Chrome hardware and software tests above. The real 2,048-row query
matrix reproduced the same error maxima and 65,320-byte device buffer
plan. The forced loss test restarted on WASM. Rust 1.100.1 also built the
existing browser worker and passed all four of its module tests.
