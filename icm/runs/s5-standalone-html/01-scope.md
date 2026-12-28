# TG-011 · One offline page for the resident decoder

The [desktop worker](../s5-resident-decode/04-delivery.md) at `5867110`
loads separate JS, shaders and WASM files. Package the already tested
local HTML demo from source for [US-11](../../../docs/PO.md) on the same
generation branch, stacked on [#45](https://github.com/jeremienunez/tacosGPU/pull/45).
Preserve the existing hosted build and the CPU fallback.

- Build from `scripts/build_web.sh` outputs. Include the three WASM
  binaries, shaders, client, worker and page. Pin the development bundler.
  No model bytes, server or package manager at runtime. Reject missing
  assets and block network requests with a content security policy.
- Exercise the static document offline from file URLs in desktop Chrome.
  Check a rejected file, local model selection, first and repeated requests,
  the full 128-ID digest, visible metrics, abort and a fresh CPU fallback.
- Keep generated HTML under artifacts. No weights or local results in Git.
  The desktop check supplies additional evidence for W04 and W05 without
  claiming the entire mobile matrix, throughput gate or cancellation p95.
  No engine math, native changes, ARM runs or cloud work.
