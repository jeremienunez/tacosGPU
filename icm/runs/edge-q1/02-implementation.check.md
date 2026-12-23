pass

Review confirmed that the eight Rust variants use the baseline payload order
and that the model probe checks the artefact digest before indexing. Numerical
checks cover causal GQA, grouped quantization, a scale-zero overflow example
and stable KL. The experiment is isolated from production code. Both
`python3 scripts/check_bdd.py` and `git diff --cached --check` passed.
