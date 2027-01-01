# Explicit host module

Regression first in `56b3983`. The [module tests](../../../web/tests/module.mjs)
check both import triples and both missing-function cases for the SIMD
and scalar binaries. With Rust 1.100.1 the build prerequisite failed
on unresolved prefill and fragment, matching PR #43.

The only application source change adds `#[link(wasm_import_module = "env")]`
on the existing [extern block](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/worker.rs).
[worker.mjs](../../../web/worker.mjs) already provides these names in env.
No linker switches, new dependencies or relaxed symbol resolution.
Run both release builds, module tests, limits, Chrome integration and
the usual validation baseline. No change to native dispatch or W06.
