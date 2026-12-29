# MIT adoption · validation on 2026-12-29

Checked `565819a` against `33eab0f` on Linux x86-64. This is a
licensing, packaging and documentation change. Rust implementation,
inference code, model inputs and BDD statuses are unchanged.

- `python3 scripts/tests/test_license.py` previously detected the missing
  root text and package declarations. All three checks now pass.
  `cargo metadata --locked --offline --no-deps --format-version 1`
  reports MIT for all five members. The npm lockfile differs only in the
  root package license. A clean offline npm install succeeded.
- `cargo package --locked --offline --no-verify --list` lists both notices
  for each crate. Packing the core emitted a pre-existing description
  warning. Both files in the actual archive matched the root files byte
  for byte. No package was published.
- The permission text matches [the MIT template](https://opensource.org/license/mit).
  Compared the notice body and both copyright lines with the pinned
  llama.cpp and BitGPU files. The [Unicode text](https://www.unicode.org/license.txt)
  is included intact. The [inventory](../../../docs/LICENSING.md) separates
  the two external model repositories and the build tool.
- `scripts/build_web.sh` and `scripts/build_gpu.sh` produced matching
  copies. `npm run build --prefix web/standalone` and
  `npm test --prefix web/standalone` passed including the embedded text,
  CSP and asset checks. GPU and browser module checks passed.
  `node web/tests/standalone-browser.mjs artifacts/TacosGPU.html`
  passed in offline Chrome 159.0.8154.112 with the pinned file and WASM SIMD.
- The [stage baseline](../../03_validation/CONTEXT.md) passed, including
  BDD, oracles, ICM, layout, workspace tests (130 passed, 23 ignored),
  WASI (110 passed, 11 ignored), release build and wasm32 check. Formatting,
  Clippy, workflow path checks and the six roadmap tests also passed.
- Compared the parsed TODO to the base. Only `S0/license` changed
  completion. Its weight is one. The local SVG generation moved from
  99/138 to 100/138. The graphic URLs, tracked previews and publication
  workflow are unchanged. GitHub publication depends on a later merge.
