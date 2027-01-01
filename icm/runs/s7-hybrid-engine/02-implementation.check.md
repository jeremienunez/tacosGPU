pass

Every file changed is in the scope, and each code file holds at most 200 lines. The reference and
the scenarios were committed before the plan, and each correction of the first table after a test
that failed. `check_bdd.py`, `check_layout.py`, `check_literals.py` and `git diff --check` pass.
Nothing here makes the keys and values of a text grow (W108): the plan runs a text that is held in
several pieces, and says no more of them.

Second slice, 2027-01-01: one piece of code follows the plan, the web module of a card uses it, and
the plan written by hand is gone. Each scenario entered a feature file before its code, W65 apart,
which entered with its proof.
