pass

The [handoff](04-delivery.md) names the two review branches, the native
checks in [stage 03](03-validation.md) and the remaining TG-006 work.
The README, BDD, TODO, active item and changelog agree with those checks.
On the delivery changes, `python3 scripts/check_icm.py`,
`python3 scripts/check_bdd.py`, `python3 scripts/check_layout.py` and
`git diff --check` passed. The release and device gates remain separate.
