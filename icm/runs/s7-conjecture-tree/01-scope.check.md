pass

Scope review, 2026-12-31. The slice turns a study that exists into a check: its inputs are the
three study folders, now in Git on this branch, and pages of the repository. Measured on the
baseline `2397380` with the studies in place: `falsify.py --check` gives the 65 verdicts of the
study, the four test files of the verdicts and of the cutting pass under Python 3.10, 3.11 and
3.14, and `check_icm.py`, `check_layout.py` and `check_bdd.py` pass.

The expected behavior is written as six scenarios, each with the reason for which the check
fails. The exclusions are named: no measurement, no Rust change, no data file in place of a
quoted page, no passage search in the hosted checks.

The owner approved the five decisions of the scope the same day: the task and its names, the two
older studies on this branch, what fails the check, the words of scenario W03 and of NFR-06, and
the device that counts for scenario T01.

This gate says that the scope is coherent and can be acted on. It implies no code and no passing
check of the slice. Python 3.12, the version of the hosted runners, was not tried.
