"""Entrees, poids et reference, communs a tous les essais."""
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "research/edge"), str(ROOT / "research/horizonkv")]
import model_probe as p  # noqa: E402

GGUF = Path(os.environ["BONSAI_GGUF"])              # Bonsai 1.7B Q1_0, empreinte controlee
DATA = Path(os.environ["KV_PLANES_DATA"])            # hors du depot, sur disque : plusieurs Go
JUDGE = (("docs/PO.md", "docs/FORMAT.md"), p.HELD_OUT)
CALIB = tuple(f"docs/{n}.md" for n in ("MEMORY", "SESSION", "ATTENTION", "CLI",
                                       "CONFIGURATION", "OPERATORS", "BLOCK", "WEIGHTS"))
COMMIT = "f4a318d"
CALIB_COMMIT = "cf9a2be"
SPLIT, LENGTH = 384, 512


def weights():
    with GGUF.open("rb") as f:
        assert hashlib.file_digest(f, "sha256").hexdigest() == p.MODEL_SHA
    return np.memmap(GGUF, mode="r", dtype="u1")


def tokens(data, names, length=LENGTH, commit=COMMIT):
    """Identifiants des fichiers, lus au commit historique."""
    class Corpus:
        def resolve(self):
            return self
        parents = property(lambda self: [None, None, self])
        def __truediv__(self, name):
            self.name = name
            return self
        def read_bytes(self):
            return subprocess.check_output(["git", "-C", str(ROOT), "show", f"{commit}:{self.name}"])
    keep = p.LENGTH, p.CORPUS, p.Path
    p.LENGTH, p.CORPUS, p.Path = length, names, lambda _: Corpus()
    try:
        return p.probes(data[:5945120].tobytes())
    finally:
        p.LENGTH, p.CORPUS, p.Path = keep


def judged(data):
    rows = []
    for names, tag in zip(JUDGE, ("probe512", "holdout")):
        ids = tokens(data, names)
        known = json.loads((ROOT / f"research/edge/data/{tag}.json").read_text())
        assert hashlib.sha256(ids.tobytes()).hexdigest() == known["probe"][1]
        rows.append(ids)
    return np.concatenate(rows)
