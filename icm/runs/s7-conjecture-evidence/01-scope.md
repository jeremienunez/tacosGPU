# TG-017 · What a verdict of the tree may rest on

Correction of [pull request 72](https://github.com/jeremienunez/tacosGPU/pull/72), on
`correction/tg-013-competitor-baseline/pr-72-03` from `495a934`. A review that the owner handed
over on 2026-12-31 found three weaknesses in the
[tree of conjectures](../../../research/conjectures/README.md):

- **A check could stand on nothing.** X1 stood with all its measures removed but one. X2b stood
  with 87 exact outputs of 90, the other engine having the same three errors, and with no data.
- **A parent kept a sentence that its child had lost.** X3 said that the WebGPU witness follows
  CUDA on the 4B. X3a refutes it, was set aside, and X3 stayed green.
- **"Seen twice" was one rule for everything.** Two independent observations, one error met twice
  and the measures of one session at one temperature do not weigh the same.

Acceptance, [CJ07 to CJ10](../../../features/conjectures.feature):

- CJ07: when a child that weighs nothing is refuted or contested, its parent does not stand, and
  the check fails, until the sentence of the parent is read again.
- CJ08: a leaf whose test lacks a path, a session, a device or a text that it needs is untested,
  never standing, and its reading names the gap.
- CJ09: the repeats of one session contest a leaf and do not refute it. The verdict says what
  carries it: one observation, several, or several devices.
- CJ10: every check is run on changed copies of its records and must change its verdict. A leaf
  left out is named with its reason.
- The root is not refuted, no refuted conjecture is deleted, and each verdict that moves is
  explained.

Outside: a graph of what each conjecture depends on, and an order of the experiments by what they
would settle. The same review proposes them; they are new functions and not corrections.
