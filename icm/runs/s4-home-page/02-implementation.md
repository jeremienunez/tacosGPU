# The conversation and the page

[prompt.rs](../../../crates/tacosgpu-web/src/prompt.rs) reads either a text
or message records and writes their tokens for both paths. The CPU worker
has a second export and the WebGPU request uses the top bit of its word.
`generate()` takes an array of messages in [index.mjs](../../../web/index.mjs).
[W09](../../../features/worker.feature) covers the records and each refusal.

The [page](../../../web/site/index.html) keeps the conversation
([dialogue.mjs](../../../web/site/chat/dialogue.mjs)) and drops the oldest
exchange when 512 slots are full. A stop ends the worker, so
[engine.mjs](../../../web/site/chat/engine.mjs) opens it again at the next
message. [machine.mjs](../../../web/site/machine.mjs) picks the path.
[model.mjs](../../../web/site/chat/model.mjs) downloads the pinned file and keeps
it in the browser. The worker still verifies the SHA-256.

New development packages, all pinned: three Fontsource fonts, since the
identity names them and a remote font service would see each visitor, and
Playwright Core, which only drives Chrome in the test.
