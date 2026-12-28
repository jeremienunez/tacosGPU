# Implementation · bounded conversion and evaluation

The [hybrid lab](../../../research/hybrid/README.md) runs outside the
normal inference path. A 28-byte PTQ1_0 block stores 128 ternary
weights and a binary16 scale at bytes 26 and 27. The Rust LUT extracts
the base-three digits of 16 interleaved five-trit bytes, eight more
five-trit bytes and two four-trit bytes. The two 16-byte output planes
mark positive and negative positions. Reject non-finite scales and
incomplete blocks. One tile holds 8,192 blocks and uses 507,904 bytes
for input, planes and scales. The fixed WASM exports return offsets
into an owned tile. No Rust unsafe block is used.

The [binding](../../../research/hybrid/adapter.mjs) checks the SHA-256
of the locally built external module. In memory only, it changes the
loader route so the existing sinks receive Rust-decoded planes directly.
BitGPU still provides the manifests, dense weight handling, Hadamard
rotations, attention and recurrent kernels, KV and generation loop.
The [runtime](../../../research/hybrid/runner.mjs) checks the hardware,
budget and context before requesting a stream. Count explicit buffer
requests and explicit destroys. The counter excludes driver, JS and
other OS allocations. A worker is discarded after an error.

The [offline page](../../../research/hybrid/mobile.html) asks for available
memory, checks the file size and uses chunk digests. The caller must
supply an accurate estimate. The page adds a 768 MiB margin plus 320 MiB
of workspace for 4B and 9B or 512 MiB for 27B beyond the static plan.
These are lab estimates, not universal hardware requirements. The page
cannot access Android thermal sensors. It runs one request on demand.

The test suite includes trit placement, multiple tile boundaries, bad
sizes and scales, memory refusal, mismatched model profiles, invalid
outputs and strict scoring. Initial Rust tests could not resolve the
converter before it was implemented. A first standalone build failed
to start a local module worker. The new builder bundles a classic
worker with the external runtime at build time. The page requires no
network or external script URL. The new model-free check runs in the
existing browser CI job. The model tests are local, separate evidence.

## Separate instruction control

After observing poor direct arithmetic scores, keep the original
eight tasks and add a separate 384-token comparison. Use the same
512-position check for every call. Reject missing or duplicate
final-answer markers and count truncation as unsuccessful. The
request guard first failed to allow the new length, then passed at
the exact 128 + 384 boundary while rejecting 129 + 384. The page
offers the short and extended versions of the same first task.
