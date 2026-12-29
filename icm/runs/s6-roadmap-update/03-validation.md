# TG-012 · Documentation validation on 29 December 2026

Compared `c203618` with `423f39e` on Linux x86-64, Python 3.14.4,
Rust 1.100.1 and Node 24.15.0. All measurements below were rechecked
from existing files. No device or model inference was started.

## Device and desktop records

- `node research/prefill/profile/sharing.mjs` passed. Independently
  checked the two OnePlus input lengths in the [request CSV](../../../research/prefill/profile/sharing-requests.csv).
  Each length has 27 entries, a single output digest and 128 generated
  IDs per entry. Six measured entries per engine give the medians in
  the [device matrix](../../../docs/DEVICES.md). They are different
  workloads from the 15-ID ARM and WASM comparison.
- Reduced [RTX session ratios](../../../research/prefill/profile/rtx-sessions.csv)
  by prompt and then across five prompts. The result is +20.36% versus
  BitGPU. The [full record](../s6-rtx-projections/03-validation.md) counts
  105 matches in each of two trials including warm-ups.
- Recomputed the three local file digests with Python `hashlib` and
  checked byte lengths against the pinned model records. Matched all
  168 WebGPU response pairs by request ID, output IDs and stop. Checked
  4/3/2 differences against the separate CUDA replay. All speed samples
  share the numeric input digest from the [128-ID control](../s6-long-input/03-validation.md).
- Verified each decode rate against token timestamps and each TTFT
  against its recorded value within 0.00001 of the exported unit.
  All 72 rows in [timings.csv](../../../research/scaling/timings.csv)
  match the local timing export. Recomputed the nine decode medians
  and checked tracked buffer peaks, direct task counts, dialogue stops
  and the separate arithmetic follow-up against archived records.
  The source logs stay local. No claim about phone performance, energy,
  sustained decode, independent hybrid execution or general reasoning.

## Documentation and regression checks

The [validation baseline](../../03_validation/CONTEXT.md) passed.
BDD reported 127 mapped and 11 planned scenarios. Python oracles, ICM,
layout, release build and wasm32 check passed. The Rust workspace had
130 passes and 23 ignored. WASI had 110 passes and 11 ignored.
`python3 scripts/tests/test_license.py` and
`python3 scripts/tests/test_roadmap.py` passed three and six checks.

Checked local Markdown targets, section links and image paths, including
the new reports. Compared the parsed backlog against the base.
All 44 task IDs, stages, weights and completion states match. Five
unweighted tasks were added. Both desktop and mobile previews generated
at 100/138 (72%) match the published assets at `f677a0c` byte for byte.
Both live links in each of README and TODO are unchanged. ETA remains
unavailable. The checks do not establish availability of third-party URLs.
