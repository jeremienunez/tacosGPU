# TG-010 · Worker prepared for review

The initial branch `feature/tg-010-wasm-worker` starts at the
[#41 merge](https://github.com/jeremienunez/tacosGPU/pull/41) `54329cd`.
The [mobile follow-up](../s4-mobile-generation/04-delivery.md) records
the later publication. The [browser guide](../../../docs/WEB.md)
and [validation](03-validation.md) refer to tested source `2f0e542`.
The [typed client](../../../web/index.d.mts) controls one worker.
Its JavaScript handles transfers and lifecycle. Rust validates and
evaluates the model. The two build variants share a configurable
linear memory bound. No weights or WASM binaries are committed.

[W06](../../../features/worker.feature) is mapped. The
[TG-010 checklist](../../../TODO.md) remains open, as do
W01, W04 and W05. Roadmap markers and README stayed intact.
TG-009 is developed independently, so this worker still prepares
its own rows. Reconcile the memory plan before promoting it.

Next, run the [browser trial](../../../web/tests/browser.mjs) on
Android Chromium with the pinned file and verify that the page remains
responsive, the offline token prefix matches and cancellation releases
the worker on the phone.
