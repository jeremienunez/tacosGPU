# TG-012 · Three-way comparison available locally

The [Intel PR #54](https://github.com/jeremienunez/tacosGPU/pull/54)
was opened on `main` at `28586c9` with head `e6af753`. The
[push](https://github.com/jeremienunez/tacosGPU/actions/runs/52271962359),
[review](https://github.com/jeremienunez/tacosGPU/actions/runs/52272007159)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52272007267)
passed. GitHub recorded the merge during the device trials at
`5a60b0e`. Both [core checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52273880621)
and [roadmap publication](https://github.com/jeremienunez/tacosGPU/actions/runs/52273880523)
succeeded on the merge. Its file tree matches the tested head.

These [additional measurements](03-validation.md) and their
[French guide](../../../research/prefill/PARTAGE.fr.md) are separate,
on `feature/tg-012-permanent-kv-comparison` from the Intel review head.
The comparison is ready for its own review against `main` at
`5a60b0e`. CI replays the compact table and the reducer tests.
No release or change to the default worker, README or progress automation. The local interactive report and ZIP
include sensor traces, portable test drivers and timing exports. The
temporary Android USB route was removed. The background application
was no longer in the stopped state at the end of the run.

Keep the desktop original and leave the phone variant experimental.
The small phone delta and RTX regression need a paired test within
one resident worker, on held-out lengths and text types, before
deciding any adapter-specific defaults. W03 and G4 remain planned.
