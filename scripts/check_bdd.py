#!/usr/bin/env python3
"""Check Gherkin scenario IDs and one-to-one mapping for the implemented slice.
This deliberately does not pretend to be a full Cucumber parser/runner.
Rust integration tests execute the Given/When/Then assertions.
"""
from pathlib import Path
import re
root = Path(__file__).resolve().parents[1]
seen = {}
for path in sorted((root / "features").glob("*.feature")):
    tags = []
    for line in path.read_text().splitlines():
        stripped = line.strip()
        if stripped.startswith("@"):
            tags.extend(stripped.split())
        elif stripped.startswith("Scénario:"):
            ids = [t[1:] for t in tags if t.startswith("@bdd_")]
            status = [t[1:] for t in tags if t in ("@implemented", "@planned")]
            assert len(ids) == len(status) == 1, (path, line, tags)
            assert ids[0] not in seen, ids[0]
            seen[ids[0]] = status[0]
            tags = []
rust = "".join(path.read_text() for path in sorted((root / "crates/tacosgpu-core/tests").glob("*.rs")))
implemented = {key for key, value in seen.items() if value == "implemented"}
tests = set(re.findall(r"#\[test\]\s*fn\s+(bdd_\w+)\(", rust))
assert implemented == tests, (implemented - tests, tests - implemented)
print(f"BDD registry: {len(implemented)} mapped Rust tests, {len(seen)-len(implemented)} future scenarios, {len(seen)} total.")
