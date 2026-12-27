pass

All five [scenarios](../../../features/cli.feature) now have integration
tests. `python3 scripts/check_bdd.py` found 106 bindings and 11 planned
scenarios. `python3 scripts/tests/test_bdd.py`, the workflow path and
command checks, `python3 scripts/check_layout.py` and `git diff --check`
passed. The executable uses the existing public core, with all I/O in
the CLI. Execution evidence belongs to stage 03.
