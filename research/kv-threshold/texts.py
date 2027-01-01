"""The texts of the trials, cut into tokens and frozen by their hash.

    python3 texts.py MODEL.gguf TOKENIZE SOURCES OUT
    python3 texts.py --far MODEL.gguf TOKENIZE SOURCES OUT

TOKENIZE is the program `llama-tokenize` of the reference runtime. SOURCES holds the books
(`books/`) and the conversations that `talk.py` wrote (`talk/`). The documents and the
programs are those of this repository at COMMIT. OUT receives one file of tokens per text.
Each text has LENGTH tokens; with `--far`, the two texts of the second stage, of FAR_LENGTH
tokens. The recall texts are in recall.py.
"""
import ast
import csv
import hashlib
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

LENGTH, FAR_LENGTH, COMMIT = 8192, 32768, "6ac0dc3"
# Characters read for one text: more than LENGTH tokens of any kind.
ENOUGH = 60_000
START = "*** START OF"
# Public-domain books of Project Gutenberg, by their number there.
BOOKS = {
    "pg5097.txt": "53507b025cd3580f4fbfa546baabb36f25adfb48b581c5b5016d91ad69d36c68",
    "pg13951.txt": "46c01913219e6ff165256b8cbcaec7034b004f785a147341911b3caee70ccfcc",
    "pg2701.txt": "b5e88b71a1cda068e9ab1d94344c9d932338ba6da1a66def97a1aecd9cfcc87d",
    "pg1342.txt": "db9ada266958b1876bb95abedc2e9531813daafcb2ff9c6cf1218d1bfe856883",
}
# The share of the book where each text starts: far from its title and from its licence.
WHERE = 0.3
PROSE = {"prose-fr-1": "pg5097.txt", "prose-fr-2": "pg13951.txt",
         "prose-en-1": "pg2701.txt", "prose-en-2": "pg1342.txt"}
REPOSITORY = {
    "docs-fr": ("docs/PO.md", "research/edge/RESULTS.fr.md", "research/horizonkv/RESULTS.fr.md"),
    "docs-en": ("docs/HYBRID.md",),
    "code-rust": ("crates/tacosgpu-core/src/hybrid/",),
    "code-python": ("scripts/",),
}
# The long texts. The French one starts with the passage that hides the numbers of `recall-fr-5`:
# seven thousand tokens, and the second stage is judged from 8,192 on.
FAR_PROSE, FAR_WHERE = {"far-prose-fr": "pg13951.txt"}, 0.6
FAR_REPOSITORY = {"far-code-rust": ("crates/tacosgpu-core/tests/",)}
SUFFIXES = {"code-rust": ".rs", "code-python": ".py", "far-code-rust": ".rs"}
TALKS = ("talk-fr", "talk-en")


def book(folder, name):
    """A book after its title page, in one string."""
    data = (folder / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != BOOKS[name]:
        raise ValueError(f"{name}: not the book of the study")
    text = data.decode("utf-8-sig").replace("\r\n", "\n")
    return text[text.index("\n", text.index(START)):]


def passage(folder, name, where=WHERE, size=ENOUGH):
    """A passage that starts with a paragraph."""
    text = book(folder, name)
    start = text.index("\n\n", int(len(text) * where)) + 2
    return text[start:start + size]


def repository(name, places, size=ENOUGH):
    """Files of this repository at COMMIT, one after the other, in the order of their names."""
    def git(*words):
        return subprocess.run(("git", *words), capture_output=True, check=True,
                              cwd=Path(__file__).parent, text=True).stdout
    top = git("rev-parse", "--show-toplevel").strip()
    text = ""
    for place in places:
        names = [place] if not place.endswith("/") else \
            [line for line in git("-C", top, "ls-tree", "-r", "--name-only", COMMIT, place).splitlines()
             if line.endswith(SUFFIXES[name])]
        for path in names:
            text += git("-C", top, "show", f"{COMMIT}:{path}") + "\n"
            if len(text) > size:
                return text[:size]
    return text


class Tokens:
    """Text into tokens, by the reference runtime, with the vocabulary of one file."""

    def __init__(self, program, model):
        self.command = [str(program), "-m", str(model), "--stdin", "--ids", "--log-disable", "--no-bos"]

    def __call__(self, text, special=False):
        command = self.command + ([] if special else ["--no-parse-special"])
        done = subprocess.run(command, input=text.encode(), capture_output=True, check=True)
        return ast.literal_eval(done.stdout.decode().strip().splitlines()[-1])


def frozen(ids):
    return hashlib.sha256(np.asarray(ids, "<i8").tobytes()).hexdigest()


def recognized(model, name, ids, table=Path(__file__).parent / "data" / "texts.csv"):
    """Refuse the tokens of a text that are not those of the study."""
    with open(table, newline="") as file:
        known = {(row["model"], row["text"]): row["sha256"] for row in csv.DictReader(file)}
    if (model, name) not in known:
        raise ValueError(f"{name}: not a text of the study for {model}")
    if known[model, name] != frozen(ids):
        raise ValueError(f"{name}: not the text of the study for {model}")


def short(tokens, sources, model):
    texts = {name: tokens(passage(sources / "books", origin)) for name, origin in PROSE.items()}
    texts |= {name: tokens(repository(name, places)) for name, places in REPOSITORY.items()}
    return texts | {name: tokens((sources / "talk" / model / f"{name}.txt").read_text("utf-8"), True) for name in TALKS}


def long(tokens, sources):
    size = ENOUGH * FAR_LENGTH // LENGTH
    texts = {name: tokens(passage(sources / "books", origin, FAR_WHERE, size)) for name, origin in FAR_PROSE.items()}
    return texts | {name: tokens(repository(name, places, size)) for name, places in FAR_REPOSITORY.items()}


def main(*words):
    far = words[0] == "--far"
    model, program, sources, out = words[far:]
    sources, out, tokens, length = Path(sources), Path(out), Tokens(program, model), FAR_LENGTH if far else LENGTH
    out.mkdir(parents=True, exist_ok=True)
    for name, ids in (long(tokens, sources) if far else short(tokens, sources, Path(model).stem)).items():
        if len(ids) < length:
            raise ValueError(f"{name}: {len(ids)} tokens, {length} wanted")
        np.save(out / f"{name}.npy", np.asarray(ids[:length], "<i8"))
        print(json.dumps({"text": name, "tokens": length, "sha256": frozen(ids[:length])}), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
