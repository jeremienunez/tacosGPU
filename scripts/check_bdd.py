#!/usr/bin/env python3
"""Check Gherkin scenario IDs and one-to-one mapping for the implemented slice.

This deliberately does not pretend to be a full Cucumber parser/runner. Who executes the
Given/When/Then assertions of an implemented scenario is told by its tags:
- without a tag, one Rust integration test that carries its name;
- `@navigateur`, one browser script of web/ that says `passed("<its name>")` once the steps
  have passed. Nobody runs it on a hosted machine: its run report holds the run.
"""
from collections import Counter
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BROWSER = "@navigateur"
RUST = re.compile(r"#\[test\]\s*fn\s+(bdd_\w+)\(")
SCRIPT = re.compile(r"\bpassed\(\"(bdd_\w+)\"\)")


def scenarios(root):
    """Each scenario by its name: whether it is implemented, and whether a browser proves it."""
    seen = {}
    for path in sorted((root / "features").glob("*.feature")):
        tags = []
        for line in path.read_text(encoding="utf-8").splitlines():
            stripped = line.strip()
            if stripped.startswith("@"):
                tags.extend(stripped.split())
            elif stripped.startswith("Scénario:"):
                ids = [t[1:] for t in tags if t.startswith("@bdd_")]
                status = [t[1:] for t in tags if t in ("@implemented", "@planned")]
                assert len(ids) == len(status) == 1, (path, line, tags)
                assert ids[0] not in seen, ids[0]
                seen[ids[0]] = (status[0] == "implemented", BROWSER in tags)
                tags = []
    return seen


def proofs(what, pattern, files):
    """The names that these files prove. Each integration test is its own binary, and each script
    its own run: names are counted across them, so a second proof cannot silently pass."""
    found = Counter()
    for path in files:
        found.update(pattern.findall(path.read_text(encoding="utf-8")))
    twice = sorted(name for name, count in found.items() if count > 1)
    assert not twice, f"{what} defined more than once: {twice}"
    return set(found)


def check(root=ROOT):
    """The line that sums the registry up. A scenario without its proof, or the reverse, fails."""
    seen = scenarios(root)
    tests = proofs("Rust test", RUST, sorted((root / "crates").glob("*/tests/*.rs")))
    web = [path for path in sorted((root / "web").rglob("*.mjs")) if "tests" in path.parts]
    pages = proofs("browser script", SCRIPT, [path for path in web if "node_modules" not in path.parts])
    for browser, proved, what in ((False, tests, "Rust test"), (True, pages, "browser script")):
        wanted = {name for name, (done, page) in seen.items() if done and page == browser}
        assert wanted == proved, (f"without a {what}: {sorted(wanted - proved)}",
                                  f"a {what} without its scenario: {sorted(proved - wanted)}")
    future = sum(not done for done, _ in seen.values())
    return (f"BDD registry: {len(tests)} mapped Rust tests, {future} future scenarios, "
            f"{len(seen)} total, {len(pages)} proved in a browser.")


if __name__ == "__main__":
    print(check())
