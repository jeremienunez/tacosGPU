# TG-011 · Greedy Bonsai with WebGPU projections

From `72349a5`, combine the [worker](../../../docs/WEB.md) and
[W07 projection](../../../docs/WEBGPU.md) for [US-09](../../../docs/PO.md).
Use the verified [Bonsai file](../../../docs/MODEL.md), unchanged
tokenizer, Greedy session, F32 cache at context 512 and text stream.
Explicit opt-in only. Each block needs seven Q1 projections. Count
the output head separately and include feedback of the last ID.

- W08. Plan the resident Q1 payload, largest input, output and readback
  against a per-worker device budget. Check exact admission, a byte
  short, dispatch and binding limits. Use baseline WGSL, split the
  vocabulary projection, reuse one pipeline, upload each table once.
- Exercise the [public prompts and IDs](../../../fixtures/bonsai-1.7b/README.md)
  in a dedicated Chrome worker with Playwright and WebAssembly JSPI.
  Require one-token ID 25, 392 block projections and one head. Require
  eight even-numbers IDs and try the [128-ID comparison](../../../crates/tacosgpu-cli/src/engine/pinned.rs).
  Distinguish software GPU, physical adapter and CPU fallback.
- Exercise startup fallback, cancellation and device failure. Reject a
  failed active generation explicitly without duplicating streamed IDs.
  Loading the default worker must remain independent of GPU support.

This is desktop evidence toward [W02/W05](../../../features/roadmap.feature).
No mobile run, performance target, BitGPU comparison, production default
change, general score bound or claim that all operators run on WebGPU.
