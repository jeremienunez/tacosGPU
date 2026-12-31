# One check, two fields and six scenarios

- [check_conjectures.py](../../../scripts/check_conjectures.py) is the entry: it prints one line per reason to fail and
  stops with code 1, or one line that sums up a pass. The reasons live in [gate.py](../../../research/conjectures/gate.py)
  as functions that take texts and give lines, so each is tested without a file.
- A changed file is named with the leaves that read it, from the digests that `verdicts.csv`
  already holds. When a file changed, the two "out of date" lines are not printed as well.
- A leaf whose test cannot read the record is named: [falsify.py](../../../research/conjectures/falsify.py) turns the error
  of a missing file or of a sentence that a page no longer holds into one line with the leaf.
- A leaf may hold `scenario`, a list of whole tags, and `rule`, the name of a trial and the
  SHA-256 of its section of the [rules file](../../../research/conjectures/trials/criteria.md). [tree.py](../../../research/conjectures/tree.py) refuses a short name
  such as `W03` and a digest that is not 64 hexadecimal digits. The [computed tree](../../../research/conjectures/ARBRE.fr.md)
  shows both under the leaf. `verdicts.csv` did not change, byte for byte.
- The matrix is read by its first and last cells. A row may name several scenarios
  (`T01/T02`, `Q15–16`). A status is "passed" when it starts with that word, as the page
  already writes it: "Planned in the registry. Passed on…" is not.
- A rule ends at the next heading of its level, so a later trial added below changes no
  recorded digest.
- Links: `bdd_w03` from W3a, W3b, W3c and D2; `bdd_a02` from N8; `bdd_t01` from D1;
  `bdd_k01` from M1 and M11, read again: M1 is the quality of the rounding against F32,
  M11 the measured working memory. Scenario W03, NFR-06 and the next test of D1 carry the
  words that the owner approved.
- The [hosted checks](../../../.github/workflows/ci.yml) gain six steps. The [scope](../../01_scope/CONTEXT.md) and [validation](../../03_validation/CONTEXT.md) contracts,
  the [template](../../_templates/work-item.md), the [development page](../../../docs/DEVELOPMENT.md) and the [guide](../../../research/conjectures/README.md) of the study say how
  to use it.

## Tests

[test_conjectures.py](../../../scripts/tests/test_conjectures.py), 18 tests under the names of [CJ01 to CJ06](../../../features/conjectures.feature). One runs the check on
a copy of the repository: it passes, a page read by two leaves changes, it fails and names
the page and the leaves, `falsify.py` runs, it passes again and `verdicts.csv` differs; then
the page is removed and the check names the file and the leaf.

Nineteen faults were planted one at a time in `gate.py`, `tree.py` and `falsify.py`. The
first pass left one uncaught: a refuted leaf that was set aside was named among those
that refute the root. A test was added for it; the second pass caught the nineteen.

## Deviations

- Added, and not in the scope: `python3 research/conjectures/gate.py <trial>` prints the
  digest that a new trial leaf records. Without it the guide had no command to give.

## Known limits

- The two rules that exist were recorded here after their trials ran. Git shows them
  entering with their results in one commit: the lock holds from this commit on, and
  the study's own account stands for what came before.
- A status that says "passed" elsewhere than at its start is not seen.
- Nine leaves read a page and not a data file. Rewording one of these pages fails the
  check until the verdicts are computed again.
- The check does not look at the two test files of the passage search, which need numpy
  and requests.

## Validation commands

```sh
python3 scripts/check_conjectures.py
python3 scripts/tests/test_conjectures.py
python3 research/conjectures/tests/test_tree.py
python3 research/conjectures/tests/test_records.py
python3 research/conjectures/tests/test_falsify.py
python3 research/conjectures/tests/test_corpus.py
python3 scripts/check_bdd.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/readme_facts.py
```
