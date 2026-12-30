#!/usr/bin/env python3
"""Check the figures, models and links of README.md against the repository.

Without --write, nothing is changed and any difference is an error. See docs/README_FACTS.md.
"""
import argparse
from pathlib import Path
import sys

from readme.facts import load
from readme.links import broken
from readme.text import review

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="write the figures of the sources into README.md")
    path, facts = ROOT / "README.md", load(ROOT)
    text = path.read_text(encoding="utf-8")
    if parser.parse_args().write:
        written, _ = review(text, facts)
        if written != text:
            path.write_text(written, encoding="utf-8")
            print(f"README.md: {sum(a != b for a, b in zip(text.splitlines(), written.splitlines()))} lines written.")
        text = written
    problems = review(text, facts)[1] + broken(ROOT, text)
    if problems:
        sys.exit("\n".join([*problems, "Figures: run python3 scripts/readme_facts.py --write. The rest is yours to correct."]))
    print(f"README: {len(facts)} facts from {len({fact.source for fact in facts.values()})} files, figures and links agree.")


if __name__ == "__main__":
    main()
