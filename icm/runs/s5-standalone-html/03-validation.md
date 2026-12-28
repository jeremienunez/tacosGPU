# Standalone PC checks · 2026-12-28

Verified `01c347f` on Linux x86-64, Rust 1.100.1, Node 24.15.0, npm
11.12.1 and Chrome 159.0.8154.112. The [stage baseline](../../03_validation/CONTEXT.md)
passed. Workspace tests passed 130 with 23 opt-in tests ignored. WASI core
passed 110 with 11 ignored. Formatting, Clippy, workflow path, BDD,
independent oracle, layout, ICM and release build all passed.

```sh
scripts/build_web.sh
node web/tests/module.mjs
web/tests/limits.sh
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
npm run build --prefix web/standalone
npm test --prefix web/standalone
```

A clean package install with no NODE_PATH loaded only the pinned developer
tools. The two Node tests checked CSP hashes, no remote script or style
dependency, the Blob worker and byte equivalence against all five built
assets. A second build over the same inputs was byte-identical.
The standalone file measured 547,307 bytes raw, 213,546 gzip level 9 and
133,839 Brotli with Node defaults, including the UI and all three backends.
SHA-256 `a11d30a8432c3d518604d08a35284f81564cbc1c47bd10fd394a2cdaf9227157`.
Different compilers can produce different bytes.

## Browser verification

The first scratch harness omitted the expected vendor, which made its
adapter assertion fail. The [checked-in test](../../../web/tests/standalone-browser.mjs)
accepts an explicit VENDOR and checks the physical adapter on request.
It uses a browser context that is already offline at file navigation.

```sh
HEADED=1 REQUIRE_HARDWARE=1 VENDOR=nvidia node web/tests/standalone-browser.mjs
HEADED=1 REQUIRE_HARDWARE=1 VENDOR=intel node web/tests/standalone-browser.mjs
node web/tests/standalone-browser.mjs
```

Used the [same desktop launch settings](../s5-resident-decode/03-validation.md)
in CHROME_ARGS with the corresponding Vulkan driver, local pinned GGUF
and Playwright. Both NVIDIA Blackwell and Intel Xe-LPG produced the
128-ID reference digest with 17 reads. Both rejected a short file,
closed the worker on cancellation and restarted on CPU with a smaller
device budget. A separate headless run used WASM SIMD. No HTTP request,
companion resource load or page error was observed. This is a desktop
functional check. It makes no new timing, ARM or mobile claim.
