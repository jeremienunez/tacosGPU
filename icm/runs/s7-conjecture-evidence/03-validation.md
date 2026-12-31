# What a verdict may rest on, checked

Run on 2026-12-31 on the desk computer, Linux x86-64, Python 3.14.4, on
`correction/tg-013-competitor-baseline/pr-72-03` with `feature/tg-013-web-context` at `4e94aa3`
merged in: the page, the command line and the bench are corrected in the same tree.

| Command | Result |
| :--- | :--- |
| `python3 research/conjectures/falsify.py --check` | pass: 19 refuted, 6 contested, 26 standing, 14 untested; the root is contested |
| `python3 scripts/check_conjectures.py` | pass: 65 leaves follow the record |
| the nine test files of `research/conjectures/tests/` | 83 tests pass, 8 of them the mutations of CJ08 and CJ10 |
| `python3 scripts/tests/test_conjectures.py` | 19 tests pass |
| the same under Python 3.10, 3.11 and 3.12, but for the two files of the passage search | pass |
| every other file of `scripts/tests/` | pass |
| `check_bdd.py`, `check_layout.py`, `check_icm.py`, `check_oracle.py`, `check_literals.py` | pass: 270 scenarios, 497 code files |

## The cases of the review

On changed copies of the records, the former code of `main` and this one:

| Data given to the check | Before | Now |
| :--- | :--- | :--- |
| X1, one measure left of 54 | standing | untested, and its reading names what is missing |
| X2b, 87 exact outputs of 90, the same three errors in the two engines | standing | refuted |
| X2b, no data | standing | untested |

X3 no longer says that the witness follows CUDA on the 4B: its sentence gives the four rows where
it departs.

## Faults planted

Ten faults, one at a time in a copy, each caught by at least one test file: missing data ignored;
one reading refutes any kind; the repeats of a session refute; the parent never read again, in the
tree, then in the check; a digest that forgets the verdicts; X2b compared with the other engine; a
rate that is not a number; the former sentence of X3; observations counted by reading.

## Lines of `verdicts.csv` that moved

N6, from refuted to contested, and M9, from standing to untested. The 63 other leaves keep their
status. The file gains three columns.

## Not run

- The vectors of the passage search were not computed again: they ask an outside service, and no
  verdict reads them.
- No Rust code changes here. The Rust tests, the builds, ARM64 and WASM are read on the hosted
  checks of the pull request, before its merge.
