# TG-008 · OnePlus full generation

Follow the [panel experiment](../s3-arm-panels/04-delivery.md), PO §8,
NFR-01 and US-06. The owner asks for the incremental effect of the
four-row kernel in a single response at four threads and a 4 GB ceiling.

- Use the pinned Bonsai Q1_0 model, even-numbers (15 IDs), 512 slots,
  quota 128 or EOS, greedy F32 activations/KV, identical Android binary,
  CPU set and row partition for both modes. Keep the 28 blocks, final
  vocabulary projection, attention and token loop real. No concurrent
  requests, generated weights, alternate runtime or default dispatch change.
- Under RLIMIT_AS 4,000,000,000 bytes, measure three warm-up pairs then
  five measured pairs in alternating order. Audit the first pair's score
  rows separately from measured samples. Compare all streamed IDs, reference
  prefix and stops. Report TTFT after load, prefill, steady decode using
  N−1 intervals, total wall rate, peak RSS and sensor readings. Keep host
  transfer outside clocks. Preserve failures and reject mismatched trials.
- Use an isolated copy of the tested Rust code and the existing scoped
  [row splitting](../../../research/oneplus/README.md). Verify scalar tails,
  output shape and the 151669-row head. Keep A01, A02, endurance, energy
  and shipping decisions open. The 4 GB ceiling is per process.
