# Single-file packaging

The [builder](../../../web/standalone/build.mjs) takes the output of the
unchanged [worker build](../../../scripts/build_web.sh). Only the optional
packaging step uses a pinned esbuild development dependency. It bundles
the worker and browser client separately, maps URL reads to five embedded
assets and builds an object URL for the local worker. The document pins
its CSS and script hashes and blocks outgoing connections. The file picker
and drop target supply the separate GGUF to the existing model verifier.

[Node tests](../../../web/tests/standalone.mjs) compare WASM and WGSL bytes
with the inputs and check the security policy. The [desktop test](../../../web/tests/standalone-browser.mjs)
checks file loading, full greedy IDs, cancellation and restart with the
browser already offline. CI checks the page without the model and uploads
only the generated HTML. Use the existing W04/W05 coverage boundaries.
There is no new Rust behavior in the packaging step.
