# Short sweep ready for review

On the same local `feature/tg-007-generation` branch, the
[lab](../../../research/oneplus/README.md) and [validation](03-validation.md)
document a capped single-response experiment. The portable engine remains
unchanged. The owner explicitly redirected the duration test after 391 s.
Keep its incomplete gate independent of development. No weighted roadmap
item was newly completed.

The separate local `feature/tg-007-profiling` worktree reached `c14d22d`.
The OnePlus also ran its block profiler. At the initial
handoff both branches were local. No device
artifacts left in the staging directory. Raw outputs stay outside Git.

Next, compare a persistent worker pool with scoped Q1 row splitting across
the same two actual prefix lengths, retaining word-by-word checks. Use
repeated matched trials before choosing a shipping thread cap.

## Branch publication · 2026-12-27

Verified `4e89453` on [the generation branch](https://github.com/jeremienunez/tacosGPU/tree/feature/tg-007-generation).
This is the [first review](https://github.com/jeremienunez/tacosGPU/pulls?q=is%3Apr+head%3Afeature%2Ftg-007-generation)
against main at `5937a01`. Keep the separate profiler review based on
this branch until generation lands. Retain the commits when merging
so that the [lab](../../../research/oneplus/README.md) can export `b7a4606`.
After generation lands, retarget profiling to main and check its diff
and CI again. Keep the generation branch available until retargeting.

The local preflight passed at `4e89453` with 111 workspace tests passed
and 16 ignored. Formatting, Clippy, release build, Python checks, layout,
ICM and both roadmap views passed. Check GitHub for live CI status.
