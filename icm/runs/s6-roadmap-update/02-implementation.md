# TG-012 · Evidence sources and study protocol

The [device matrix](../../../docs/DEVICES.md) links the 1.7B records.
The [backlog](../../../TODO.md) incorporates the five mobile tasks at
`67e9164` after #59. The 99/138 figure in that earlier run predates MIT.
The scope and checked states come from `423f39e`. No scenario, weight,
worker, workflow or runtime changed. Regenerate the local SVG previews
with `python3 scripts/roadmap_status.py` and compare against the generated
branch. The README and TODO retain their live URLs.

## Desktop evidence outside the shipping runtime

The [report](../../../research/scaling/README.md) uses archived desktop
outputs from the separate TG-013 prototype. Only timings, summary counts
and file identities are published. The prototype, inputs, prompts, token
sequences and weights remain outside this branch. The report supports
reduction of the recorded measurements, not end-to-end reruns of the lab.

- Check the three GGUF files using [models.sha256](../../../research/scaling/models.sha256)
  from the model directory. Compare every digest with its pinned revision.
- The prototype used BitGPU at `fb2d6c0`. Stock module SHA-256
  `ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
  Module with the importer binding
  `884353efa4ef49cbc3efc6353f7ec4d52f01f697188a31ef6322cc76764efc2e`.
  Only the load path differs. The native reference was Prism build
  12397 (`30256a29a`). Never attribute its timings to WebGPU.
- The numerical speed control uses the 128-token [number list](../../../web/gpu/tests/workload.mjs).
  For each model and path, take the median of rounds 4–8
  of [timings.csv](../../../research/scaling/timings.csv). Compute each
  rate over the last 127 intervals. Keep HTTP streaming and browser
  callbacks separate. Do not rank the loaders on these timings.
- The archived 48-case input specification SHA-256 was
  `464c4106a45ebc5498cae791a11409395eb1b3a1af800f8a38cf326f5b5deaed`.
  Replay two turns per history independently, with the recorded assistant
  message supplied on follow-up. Score the separate 40 direct tasks
  strictly. Report the 384-token arithmetic follow-up separately.
- Validate links, roadmap, baseline and ICM. Reconcile CPU and GPU
  prompt lengths before changing S0 status. H01 and G4 stay open.
