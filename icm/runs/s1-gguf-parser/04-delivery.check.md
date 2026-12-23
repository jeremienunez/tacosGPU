pass

The handoff documents match the validation record: TG-001 boxes are checked,
G02 to G10 are marked passed on x86-64 and ARM64, G01 stays planned, and the
changelog names what is still unverified. `python3 scripts/check_icm.py`,
`python3 scripts/check_bdd.py` and `git diff --cached --check` passed before
the commit that carries this record. The delivery record says the work is in
an open pull request, pushed and not merged.
