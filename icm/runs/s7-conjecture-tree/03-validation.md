# The tree of conjectures as a check, local checks · 2026-12-31

Run at `74104f2` on the desk computer, Linux x86-64, one core at the lowest priority while
a bench campaign held the machine. Nothing is pushed: no hosted runner has run this branch.

| Checked | Command or trial | Result |
| --- | --- | --- |
| The check on the branch | `python3 scripts/check_conjectures.py` | Passed: 65 leaves follow the record, root contested, 4 scenarios linked, 3 trial rules kept |
| CJ01 to CJ06 | `python3 scripts/tests/test_conjectures.py`, Python 3.10.21, 3.11.16 and 3.14.4 | 18 tests passed under each |
| The verdicts and the cutting | the four test files of the study, same three versions | 7, 6, 7 and 12 tests passed under each |
| The verdicts did not move | `verdicts.csv` against the baseline's | Byte for byte the same; the computed tree gains the lines of the two new fields |
| Each test fails for its reason | 19 faults planted one at a time | 19 caught, after one test was added |
| W03 given as passed in the real matrix | first word of its status changed, then undone | Failed with two lines: W3c is contested, D2 is untested |
| A leaf without what it forbids | `forbids` removed from N8, then undone | Failed with one line that names N8 |
| A refuted claim put back in weight | `bears` of N4b set to true, then undone | Failed: the root is refuted by N4b, and the two files are out of date |
| The registry, the records, the layout, the README | `check_bdd.py`, `check_icm.py`, `check_layout.py`, `readme_facts.py`, `test_bdd.py`, `test_layout.py`, `test_readme.py` | Passed: 253 scenarios of which 60 planned, 468 code files, 57 facts |

No line of `verdicts.csv` moved.

## Not run

- Both hosted runners, and Python 3.12, which they use.
- The Rust part of the required baseline: tests, release build, the WASM32 check and the
  WASI tests. A bench campaign held the desk computer. The branch changes no file of the
  workspace: the four Rust files it adds are the lab of the Magnitude study, outside it.
- `check_oracle.py`, which this slice does not touch.

## Limits

- The trials on the real files were made by hand and undone; the tests hold the same cases
  on small trees and on a copy.
- The limits of the [implementation record](02-implementation.md#known-limits) stand.
