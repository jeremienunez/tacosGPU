pass

The handoff documents match the validation record after the review fixes:
TG-001 boxes are checked, G02 to G10 are marked passed on x86-64 and ARM64,
the WASM32 run is described as WASI and not as a browser run, G01 stays
planned, and the changelog names what is still unverified.
`python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
`git diff --cached --check` passed before the commit that carries this
record. The delivery record says the work is in an open pull request, pushed
and not merged.
