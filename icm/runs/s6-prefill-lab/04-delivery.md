# TG-012 · Experimental branch ready locally

`feature/tg-012-webgpu-prefill` starts at `11034ed` on the local
benchmark branch. The [standard graph](../../../web/gpu/graph.mjs)
includes the bounds fix. The [INT8 prototype](../../../research/prefill/README.md)
is a separate build, without changing backend selection. The standalone
experimental HTML, PDF note and detailed exports remain build artifacts.
No remote publication or release.

[Evidence](03-validation.md) covers both strengths and limitations.
Next, compare the prototype with the ordered F32 reference on varied
multilingual, code and near-tie cases, recording first divergence and
score error. Replace the build-time source transformations with shared
shader modules before default integration. Keep mobile, energy and
sustained performance checks separate.
