# TG-010 · Linker regression on Rust 1.100.1

[PR #43](https://github.com/jeremienunez/tacosGPU/pull/43) at
`7b04139` failed [wasm-check](https://github.com/jeremienunez/tacosGPU/actions/runs/52161475323/job/161295179738)
during `scripts/build_web.sh`. The two cargo check steps had succeeded,
but the release link stopped on undefined symbols prefill and fragment.
Reproduced locally on Linux x86-64 with rustc 1.100.1 (20ddd0171)
at `56b3983` after adding the regression assertions. The test binary
could not be produced, so the Node assertions could not run yet.

Implementation `938af0e`, tested tree `49a27c7`, Node 24.15.0. Use a
fresh Cargo target directory for each toolchain. With both Rust
1.100.1 and 1.93.1 the following commands succeeded after the fix.

```sh
scripts/build_web.sh
node web/tests/module.mjs
web/tests/limits.sh
```

All four tests passed per configuration. Both builds expose exactly
env.prefill and env.fragment as functions. Instantiation with either
callback missing fails with LinkError. The 128 MiB build still rejects
an oversized model. No unexpected imports were permitted.

The [stage baseline](../../03_validation/CONTEXT.md) passed with Rust
1.100.1. The workspace passed 128 tests, 23 ignored. The WASI core
passed 110 tests, 11 ignored. BDD counted 125 mapped and 11 planned.
The Python oracle, ICM, layout, release build, wasm32-unknown-unknown
check, six roadmap tests and diff checks passed.

With the pinned GGUF and Chrome 159.0.8154.112 on Linux,
`node web/tests/browser.mjs artifacts/web` on the corrected 1.100.1
build reproduced eight expected offline IDs, the first-token and
384-token prefill cancellation cases, a fresh scalar response and
the rejection of an altered file. No mobile rerun or timing claim.
