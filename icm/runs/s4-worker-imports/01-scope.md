# TG-010 · Correct the WASM host imports for PR #43

The [wasm-check job](https://github.com/jeremienunez/tacosGPU/actions/runs/52161475323/job/161295179738)
failed on [#43](https://github.com/jeremienunez/tacosGPU/pull/43) at
`7b04139`. The two JavaScript callbacks in
[worker.rs](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/worker.rs) remained undefined
during the release link. The [JS caller](../../../web/worker.mjs) supplies
both functions under the env module. This affects both builds of the
[existing worker](../../../docs/WEB.md) for US-08.

First check the ABI with a regression test covering both actual modules.
Require only env.prefill and env.fragment, both functions, and refusal
when either binding is missing. Reproduce the CI link failure on Rust
1.100.1, then make the module explicit. Verify the default build and
128 MiB rejection, plus the earlier Rust 1.93.1 build. No global
linker relaxation, compiler pin, product behavior or W06 scope change.
Target the feature branch only.
