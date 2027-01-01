# TG-007 · Measure a pinned CPU generation

Start `feature/tg-007-generation` from `5937a01` after [#36](https://github.com/jeremienunez/tacosGPU/pull/36).
[Backlog](../../../TODO.md#generation-benchmarks), [PO](../../../docs/PO.md)
§8, US-05/12, NFR-01/02/03/07/08 and [A01](../../../features/roadmap.feature).
Keep the existing kernel benchmarks, no_std core, CLI behavior and both
automated README views. No new external dependency.

- Reuse the [pinned loader](../../../crates/tacosgpu-cli/src/model.rs) and
  [greedy loop](../../../crates/tacosgpu-core/src/session/greedy/mod.rs).
  Feed public S12 cases and the short code fixture from [fixtures](../../../fixtures/bonsai-1.7b/README.md)
  and compare input and output IDs with reference_outputs.tsv. A matching
  eight-ID prefix cannot certify a longer output. Fail on mismatch, invalid
  arguments, wrong file, insufficient context, broken stream or process failure.
- Stream IDs up to 128 or EOS at context 512 by default. Bound context to
  2048 and generation to 256. Record separate process load, request TTFT,
  prefill and steady decode (N−1 intervals, exclude EOS and stop latency).
  No first token or fewer than two IDs leaves the respective metric absent.
- Record process peak RSS and sourced temperature where readable, never
  estimates. Export per-run JSON/CSV with device and build provenance,
  settings, IDs, stop, quality scope and failures. Separate first load,
  three warm-ups and five measured reloads. Keep sustained trials separate.
- Validate arithmetic and failures offline, then use the real pinned file
  on Linux and rehearse via ADB if available. A01 remains planned until
  physical 4 GB ARM64 and quality evidence. No optimization, A02, 30-minute
  stability claim or change to the owner's KV accounting decision.

Owner follow-up during implementation: exercise a 4 GB task budget on
the OnePlus. Require a verified process address-space ceiling of
4,000,000,000 bytes for the capped profile. Report the actual device
RAM and RSS separately. This does not reproduce physical memory pressure.

During the rehearsal the generated list appeared to skip a number beyond
the eight reference IDs. Add an offline check of each observed decision
against the S13 scalar oracle, with a separate check of the even-number
prefix. Keep this analysis outside the timed process. No new logits
tolerance, corpus threshold or engine behavior.
