# One script for each group of checks

- [ci.yml](../../../.github/workflows/ci.yml) keeps what installs Rust and what sends a file. Every command that it
  had is in a script, with its options. The check of the records of the KV cache is new there.
- The compiler of types has its own package in [ci/web-types](../../../ci/web-types/check.sh): the two pages no longer bring it.
- [The guard of the models](../../../scripts/tests/test_workflow_models.py) reads the scripts of `ci/` as it reads
  the workflows: a job that fetches a real model still fails.
- One commit for each correction.
