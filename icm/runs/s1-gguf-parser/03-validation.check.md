fail: native ARM64 tests have not run for this revision

Every required command in the [validation record](03-validation.md) passed on
Linux x86-64 for `c870e3f`, and the core compiled for WASM32. The stage
contract asks for x86-64 and native ARM64 runs on actual runners for core
changes. The branch is local, so CI has not run it on either runner.

To close: push `feature/tg-001-gguf-reader`, wait for the `Core correctness`
workflow, link its run in the record, and set this gate to `pass` only if the
`ubuntu-24.04`, `ubuntu-24.04-arm` and `wasm-check` jobs are green.
Do not write `04-delivery.md` before that.
