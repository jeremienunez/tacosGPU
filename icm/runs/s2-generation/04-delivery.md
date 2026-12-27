# TG-007 · Prepared for review

Local branch `feature/tg-007-generation` starts at `5937a01` after
[#36](https://github.com/jeremienunez/tacosGPU/pull/36). No push or PR.
The [guide](../../../docs/BENCHMARK.md) covers the worker, Linux and USB
commands, timing boundaries, limits, exports and offline scalar replay.
[Validation](03-validation.md) records local Rust and Python checks, model
and device details, cache measurements, observed quality and limitations.
CI configuration includes GB04 on both real-model runners. New remote
checks have not run. The roadmap workflow and both SVG links are unchanged.

The verified 4 GB limit is per process. The OnePlus has more physical RAM.
All 128 choices matched the scalar replay, yet the list skipped 58.
A01, a 30-minute sustained record and per-component profiling remain open.
The 3-point generation benchmark is the only new weighted completion.
The 2-point export checklist also asks for the separate sustained record.

Next, run the list and chat cases on physical 4 GB ARM64 Linux with
512 slots and a quota of 128, then check the recorded choices and task
quality. Keep that evidence separate from the capped phone trial.
