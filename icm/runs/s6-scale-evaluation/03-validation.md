# Documentation verification

Checked `2ef3818` against `38d97dc`. The diff adds five open checkboxes
and a link from current work. Completed counts and all ETA markers
are identical. No H01, W03 or release acceptance status changed.

- `python3 scripts/check_icm.py`, BDD, oracles and layout passed.
- `python3 scripts/tests/test_roadmap.py` passed all six checks.
  `python3 scripts/roadmap_status.py` still reports 99/138. Both SVGs
  match the published versions byte for byte.
- The [baseline](../../03_validation/CONTEXT.md) passed on Linux x86-64.
  Workspace tests had 130 passes and 23 ignored. WASI had 110 passes
  and 11 ignored. Release and wasm32 builds passed.
- `git diff --check` passed. The root README and roadmap workflow
  have no changes.

Local preparation verified the three PTQ1_0 file sizes and SHA-256
digests against the model cards' repository metadata. This confirms
file integrity only. No inference speed, model support or cognitive
score is established by this documentation change.
