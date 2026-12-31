# A check reads, one rule judges, and a parent is read again

| Commit | What it does |
| :--- | :--- |
| `63c110f` | the tests: 27 failures and 45 errors of the suite of mutations on the former checks |
| `1d96cf7` | the verdict leaves the checks; each leaf declares its evidence and what it needs |
| `2f6488a` | a parent is read again after a child set aside was contradicted |
| `88c2df8` | the guide, and a dated note on the page of results |
| `991d4da`, `aed39f5` | nine leaves named their sessions and not each series: W1 stood with 25 of its 95 series. They now need all that they read |

- **One rule for the verdicts**, in
  [evidence.py](../../../research/conjectures/evidence.py). A check returns what it read, each
  reading with its labels, and decides nothing. In `tree.json`, `needs` lists what the leaf must
  cover, and `evidence` its kind: an exact count refutes once, a measure needs two independent
  observations, the repeats of one session or an unpaired comparison only contest, and the rule of
  a trial keeps the count that it set before the measure.
- **No equality between two engines.** X2b is held to the native tokens, and X4a to the token of
  the reference: an error that both sides share is seen.
- **Parents**, in [review.py](../../../research/conjectures/review.py). A digest covers the
  sentence of the parent, those of the children and their verdicts. While it does not match, the
  tree holds the parent at contested and the check of the repository fails.
- **The support** of each verdict is in `verdicts.csv` and in the computed tree.

## Verdicts that moved

| Leaf | Before | Now | Why |
| :--- | :--- | :--- | :--- |
| N6 | refuted | contested | every reading against it comes from one session |
| M9 | standing | untested | its 49 sizes were computed with the formula that they were to test; no allocation was measured |

19 refuted, 6 contested, 26 standing, 14 untested, for 20, 5, 27 and 13 before. The root stays
contested. Every line of `verdicts.csv` gains three columns: the kind of evidence, the readings
against, the support.

## Sentences read again

Corrected, with the former sentence kept in the [computed tree](../../../research/conjectures/ARBRE.fr.md):
T, X2, X3, W, N, M, H and B. Read again and kept, each with its reason: X, W6 and W7. T now says
that the engine "decodes faster" than BitGPU: W5 shows first tokens that come later.

## Known limits

- The digest proves that a sentence was read again, not that the reading was right. The eight
  sentences and the kind of evidence of each leaf were written by an agent; the owner has not
  read them yet.
- M8 is outside the suite of mutations: its record holds synthetic values only.
- N4b and N5b rest on one session. Their rules, locked before the measure, set their own count.
- `links.csv` was computed on the former text of eight leaves: X2b, X2c, X2d, X3c, X4a, X4c, N9
  and N10. No verdict reads it, and a new one asks an outside service.
- [RESULTS.fr.md](../../../research/conjectures/RESULTS.fr.md) is a dated page: its text keeps the
  former figures, under a note that gives the new ones.
- The tests of the three new columns, and the case of CJ07 in the check of the repository, were
  written with the code or after it, not before.
