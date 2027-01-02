#!/usr/bin/env bash
# The rules of the repository and their tests: scenarios, records, layout, literals, dependencies,
# license, README, workflows and the tree of conjectures. No model, no network, no package.
set -euo pipefail
cd "$(dirname "$0")/.."
rustc --version && cargo --version && python3 --version
python3 scripts/check_bdd.py
python3 scripts/tests/test_bdd.py
python3 scripts/tests/test_license.py
python3 scripts/tests/test_readme.py
python3 scripts/readme_facts.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/tests/test_layout.py
python3 scripts/check_dependencies.py
python3 scripts/tests/test_dependencies.py
python3 scripts/check_literals.py
python3 scripts/tests/test_literals.py
python3 scripts/tests/test_workflow_models.py
# The tree of conjectures against the recorded measurements.
python3 scripts/check_conjectures.py
python3 scripts/tests/test_conjectures.py
python3 research/conjectures/tests/test_tree.py
python3 research/conjectures/tests/test_records.py
python3 research/conjectures/tests/test_evidence.py
python3 research/conjectures/tests/test_review.py
python3 research/conjectures/tests/test_mutations.py
python3 research/conjectures/tests/test_falsify.py
python3 research/conjectures/tests/test_corpus.py
