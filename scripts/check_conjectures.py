#!/usr/bin/env python3
"""Check the tree of conjectures against the repository: python3 scripts/check_conjectures.py

It fails when the tree no longer follows the recorded measurements, when a claim that the
project keeps is refuted, when a parent was not read again after a child that weighs nothing
was contradicted, when a leaf names a scenario that does not exist, when the BDD matrix gives
a measured scenario as passed too early, or when the rule of a trial changed after its measure.
It measures nothing, reads no model and opens no network.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "research" / "conjectures"))

import gate  # noqa: E402

failures, summary = gate.review()
for line in failures:
    print(f"conjectures: {line}")
if failures:
    sys.exit(1)
print(summary)
