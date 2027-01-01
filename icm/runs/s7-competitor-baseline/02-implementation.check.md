pass

Implementation review, 2026-12-31, written after the work. Each scenario of the scope has
its test, and the four commands of the implementation page pass on the desk computer. No
file under `crates/` or `web/` changes in these 25 commits. Outside `research/hybrid/` they
change the workflow files, the test that holds them, and the pages and records that named
the workflows.

This gate says that the bench is built as scoped. It says nothing of a measure.

Second slice, 2027-01-01. E45 to E49 and the new text of E10 have their tests, seen failing before
the code. Of 41 deliberate faults planted in a copy, the scenarios see 40; the last one changes
nothing that a reader could see. Outside the bench, the two programs that measure our command line
lose their bound of 2,048 tokens. Nothing was measured.

Correction after the inspection of pull request 83, 2027-01-01. Its blocking fault, rounds of two
versions added up as one gain, has a test seen failing before the code, and so do the smaller points.
Of 72 deliberate faults the scenarios see 71. Nothing was measured.
