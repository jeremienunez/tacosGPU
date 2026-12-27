# TG-008 · Reuse projection threads in one generation

On feature/tg-008-thread-reuse from `55beed3`, compare with the
[previous four-thread panel](../s3-arm-generation/03-validation.md) under
the [PO](../../../docs/PO.md) ADR-006, US-06, NFR-01 and §8. The owner
asks for a matched OnePlus trial capped to four threads and 4 GB.
Keep A02, a physical 4 GB device, automatic dispatch and energy open.

- Generate an isolated native worker as in the [panel lab](../../../research/oneplus/pairs/README.md).
  In one executable select panel4 (caller and three scoped helpers per
  projection) or pool (same four stripes, three helpers for the response).
  Preserve the panel arithmetic, the scalar tails, audit and ID stream.
  No unsafe, dependency, GGUF copy or production path change.
- Bind helper lifetimes to the verified file. Use bounded messages and
  reusable activation and output scratch. Fail on invalid shape or file
  range, nonfinite values, unavailable workers or unknown kernel. Close
  channels before joining even on errors. Include startup in load and
  teardown in request time. Count helpers created and joined.
- Test exact words, uneven vocabulary stripes, repeated calls, errors
  and clean teardown. For 15+128 IDs require 28,028 block and 128 head
  calls, 84,468 helpers created and joined by the control, 3 by the pool.
- On device use the same release binary, affinity 4–7, RLIMIT_AS of
  4,000,000,000 bytes, context 512, pinned model and even-numbers fixture.
  Audit all 128 score digests in pair one, compare all emitted IDs.
  Alternate order over three warm-up and five measured pairs. Report
  median decode, TTFT, prefill, request rates, RSS and available sensors.
  Separate the historical 1.627 tok/s from the fresh control.
