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

## Second slice · the points of load and the rules of a campaign

Written on 2027-01-01, before its code, for `feature/tg-013-campaign-rules` from `6ac0dc3`.
The owner stopped the first campaign; this slice sets the rules of the next one. Nothing is
measured here.

What the owner decided on 2026-12-31:

- The graphics processor is measured under load. The processor is not: no point there goes
  above a context of 2,048.
- No bound of ours on the context. The largest point opens the one that the model file declares.
- The phone says when a series may start, by the thermal status that it announces. No
  threshold of temperature is left.
- The 27B file is measured through llama.cpp on the desk computer, never on the phone.

What the agent proposed and the owner approved with the plan of 2027-01-01:

- Four points of load: 8,192 and 32,768 tokens of context, a long answer on the phone, and the
  whole context of the file. An engine that cannot set its context is refused there.
- Each line carries the format of its KV cache. An engine is compared with ours in the same
  format, and our exact cache is measured at the anchor point.
- A rate is compared inside one campaign only. A gain is announced on a pair of series planned
  in the campaign file, measured side by side in an order that alternates, at least three times
  and with a gap of at least 2 %. Leaf B3 of the
  [tree of conjectures](../../../research/conjectures/ARBRE.fr.md) asks for these three, and also
  for both sides in the same worker, which the bench does not do: each side has its own process
  or page. Else the line says `inconclusive` and what is missing.

In scope: the settings and the checks of these rules in the bench, with scenarios E45 to E49
and a new text for E10; the entry of the 27B file; a refused series written on its line; the two
programs that measure our command line, which no longer hold a context to 2,048.

Out of scope: any campaign and any figure; the 16-bit cache of our engine, whose format the
entries name once it exists; the text of the real campaign.

Acceptance: each scenario has its test, seen failing first; the checks of the repository pass;
`campaign.json` holds no threshold of temperature; the default campaign lists no point of load
on a processor.
