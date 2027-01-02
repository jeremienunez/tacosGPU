# One script for each group of checks

- [ci.yml](../../../.github/workflows/ci.yml) keeps what installs Rust and what sends a file. Every command that it
  had is in a script, with its options. The check of the records of the KV cache is new there.
- The compiler of types has its own package in [ci/web-types](../../../ci/web-types/check.sh): the two pages no longer bring it.
- [The guard of the models](../../../scripts/tests/test_workflow_models.py) reads the scripts of `ci/` as it reads
  the workflows: a job that fetches a real model still fails.
- [side-by-side.sh](../../../ci/side-by-side.sh) runs the rules and the Python references together, one for each
  processor. One after the other they took up to 5 min 21 s of the ten minutes of `test`, and a run passed that limit.
  The limit and the list of the checks stay.
- One commit for each correction.
