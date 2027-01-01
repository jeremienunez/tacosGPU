"""Quatre textes juges et quatre textes de calibrage pour les modeles hybrides, decoupes par llama-tokenize.

Usage : texts.py longueur   (HYB_TOOLS : dossier de llama.cpp ; HYB_TEXTS : livres du projet Gutenberg ; HYB_MODEL : un GGUF)
Quatre nombres sont enfouis dans chaque texte juge et redemandes a la fin, comme pour le 1.7B."""
import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np

DATA, TOOLS, TEXTS = (Path(os.environ[n]) for n in ("KV_PLANES_DATA", "HYB_TOOLS", "HYB_TEXTS"))
CODE = Path("/usr/lib/python3.14")
JUDGED = (("guerre-et-paix", ("pg2600",)), ("miserables", ("pg17489", "pg17493", "pg17494", "pg17518", "pg17519")),
          ("python-a", ()), ("descendance", ("pg2300",)))
CALIBRATION = (("monte-cristo", ("pg1184",)), ("mousquetaires", ("pg13951",)), ("python-b", ()), ("origine", ("../textes/darwin",)))
DEPTHS, DOORS, TAIL, CALIBRATED = (0.07, 0.30, 0.53, 0.76), ("blue", "red", "green", "yellow"), 160, 16384


def tokenize(path):
    out = subprocess.run([str(TOOLS / "llama-tokenize"), "-m", os.environ["HYB_MODEL"], "-f", str(path), "--ids", "--no-bos",
                          "--no-escape", "--no-parse-special", "--log-disable"], capture_output=True, text=True, timeout=100,
                         env={"LD_LIBRARY_PATH": str(TOOLS), "CUDA_VISIBLE_DEVICES": ""})
    return json.loads(out.stdout[out.stdout.index("["):])


def ids(text, scratch=DATA / "hyb_piece.txt"):
    scratch.write_text(text)
    return tokenize(scratch)


def book(names):
    parts = []
    for name in names:
        text = (TEXTS / f"{name}.txt").read_text(errors="ignore")
        start, end = text.find("*** START"), text.find("*** END")
        parts.append(text[text.find("\n", start) + 1 if start >= 0 else 0:end if end >= 0 else None].strip())
    return "\n\n".join(parts)


def prepared(name, names):
    """Identifiants d'une source entiere, calcules une fois."""
    ready = DATA / f"hyb_source_{name}.npy"
    if not ready.exists():
        if names:
            text = book(names)
        else:
            files = sorted(f for f in CODE.glob("*/*.py") if f.stat().st_size > 20000)
            files = files[::2] if name == "python-a" else files[1::2]
            text = "\n\n".join(f.read_text(errors="ignore") for f in files)[:1_500_000]
        np.save(ready, np.array(ids(text), "<i4"))
    return np.load(ready).tolist()


def build(fill, length, rng):
    numbers = ["".join(map(str, rng.integers(1, 10, 7))) for _ in DOORS]
    facts = [ids(f" The secret number of the {d} door is {n}.") for d, n in zip(DOORS, numbers)]
    order = rng.permutation(len(DOORS))
    asks = [ids(f" Question: what is the secret number of the {DOORS[i]} door? Answer: {numbers[i]}.") for i in order]
    tail, marks = [t for ask in asks for t in ask], []
    for i, ask in zip(order, asks):
        marks += [0] * (len(ask) - 8) + [int(i) + 1] * 7 + [0]     # un token par chiffre, puis le point
    assert len(tail) < TAIL
    room = length - len(tail) - sum(map(len, facts))
    assert len(fill) >= room, f"{len(fill)} identifiants pour {room}"
    cuts, row = [0] + [int(d * room) for d in DEPTHS], []
    for a, b, fact in zip(cuts, cuts[1:], facts):
        row += fill[a:b] + fact
    return row + fill[cuts[-1]:room] + tail, np.array([0] * (length - len(tail)) + marks, np.int8)


if __name__ == "__main__":
    length, rng = int(sys.argv[1]), np.random.default_rng(20270103)
    rows, marks = zip(*(build(prepared(*source), length, rng) for source in JUDGED))
    np.save(DATA / f"hyb_ids_{length}.npy", np.array(rows, "<i4"))
    np.save(DATA / f"hyb_digits_{length}.npy", np.array(marks))
    if not (DATA / "hyb_calibration.npy").exists():
        np.save(DATA / "hyb_calibration.npy", np.array([prepared(*source)[2000:2000 + CALIBRATED] for source in CALIBRATION], "<i4"))
    print(np.array(rows).shape, "chiffres marques", (np.array(marks) > 0).sum(1), {n: len(prepared(n, p)) for n, p in JUDGED + CALIBRATION})
