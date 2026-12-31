# The other engines in the bench · scope

- Task: TG-013. Baseline: `main` at `2397380`, which holds the [bench](../../../research/hybrid/bench/README.md)
  with a scripted engine and a scripted phone only.
- Branch: `feature/tg-013-competitor-baseline`.
- This record was written on 2026-12-31, when the branch went to a pull request, from the
  owner's decisions of 2026-12-30 and from the evidence of the work. The work itself was
  done on 2026-12-30 and 2026-12-31.

## What the owner decided

- Every engine is measured under the same conditions: same points, same phone rule, same
  definition of the decode rate. When an engine cannot hold a condition, the nearest one
  is taken and the gap is written on its line.
- Two devices: a OnePlus 15 and the desk computer with an RTX 5070 Ti Laptop. No Apple
  machine: MLX Swift is not measured here.
- The model of a series is the nearest that runs, and the line carries its rank: the same
  file; the same weights in another format; the same architecture with other weights.
  Another model only checks that a module works, and never enters the table.
- The phone manages its own temperature. The bench does not stop a series because the
  phone is warm or throttled: a throttled rate is the result, and the record shows it.
  It waits before a series and before a pass, frees memory before a series, and keeps
  one stop, the critical status that Android itself announces.
- No value is written in the code of the bench: each is a named setting of the campaign.
- No binary, model or archive enters the repository. The engines are prepared outside it,
  with a record of provenance.

## In scope

- A module for each engine: llama.cpp, LiteRT-LM, MNN, ExecuTorch, MLX on the desk GPU.
- The record of provenance, and the refusal of a file that it does not prove.
- The short trial of a series, and the backend that its output proves.
- Native engines on the phone under a guard, their installation and their removal.
- The gaps of condition on each line, the trial of the threads, and a setup judged
  against the figure that its publisher gives.
- Our engine as it is today, through its command line and through its web module, and the
  laboratory witness through the page.
- Scenarios E29 to E33 and E43 of the [bench](../../../research/hybrid/bench/bench.feature),
  each with a test seen failing before its code.

## Out of scope

- The table of the campaign and every figure of it: a later slice, once the campaign has run.
- A GPU path of our engine outside the browser.
- Any change to an engine that is measured.

## Acceptance

- Each scenario has one test. `python3 research/hybrid/bench/tests.py` and
  `bash research/hybrid/check.sh` pass, with no network, model or third-party module.
- Each prepared engine answers a short trial on its device, on the backend asked; else its
  series reads `not prepared`, with the reason.
- `scripts/check_literals.py` finds no number outside a named constant in the bench.
- No workflow that starts by itself runs a model.
