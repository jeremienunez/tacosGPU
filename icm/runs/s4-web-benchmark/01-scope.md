# TG-012 · Local measurements for one standalone request

Start from [#46](https://github.com/jeremienunez/tacosGPU/pull/46) on
`main` at `3a8ac98`. Address [S4 web metrics and benchmark](../../../TODO.md#s4--offline-web-demo)
as preparation for [US-12](../../../docs/PO.md), preserving US-10/11.
[W01, W03–05](../../../features/roadmap.feature) remain planned.
ADB listed no devices. No cloud or phone run is needed for this desktop slice.

- Keep [the existing page](../../../web/standalone/page.mjs) and its
  [worker contract](../../../web/index.d.mts). Show backend, token count,
  first-token latency and running decode rate. Add optional details with
  model load versus reuse, observed prefill, context use and throughput
  over the response. Separate explicit GPU reservations from unknown peaks.
- Time the page callbacks with a monotonic clock. Exclude loading from
  TTFT. Estimate prefill from the prefill notification to the first token.
  Use N−1 intervals from first to last token for decode. Sample cumulative
  rates at group boundaries to avoid interpreting bursts as compute speed.
  No rate for missing or zero durations. An immediate EOS has no TTFT.
- Keep only one request (1–128 output IDs or EOS, 512 slots). Offer local
  JSON and CSV for completed requests only, without prompt, output text,
  IDs, user file names, storage or telemetry. Invalidate stale reports on
  retry, error, abort and engine changes. No change to the SDK or GPU math.
- Require synthetic clock, privacy and serialization tests, offline checks
  on the pinned [GGUF](../../../docs/MODEL.md) with Chrome on NVIDIA,
  Intel and CPU fallback, a longer input, cancellation, native 128-ID
  replay, compressed sizes and the ICM validation baseline. Keep the
  [automated status](../../../docs/ROADMAP_STATUS.md) intact. No sustained
  throughput, comparative performance, device peak or release claim.
