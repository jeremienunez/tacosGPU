#!/usr/bin/env python3
"""Refuse a code file longer than 200 lines; very long test files are exempt."""
import os
import pathlib
import subprocess

LIMIT = 200
ROOT = pathlib.Path(__file__).resolve().parents[1]
CODE_SUFFIXES = {".rs", ".py", ".mjs", ".js", ".sh", ".cpp", ".h", ".cmake"}
# Code that predates the rule keeps its length until TG-003 splits it. It may not grow.
OLDER_CODE = {
    "crates/tacosgpu-core/src/matrix.rs": 258,
    "research/edge/lab.rs": 239,
    "research/edge/model_probe.py": 267,
}


def is_code(path):
    workflow = path.parts[:2] == (".github", "workflows")
    return path.suffix in CODE_SUFFIXES or workflow or path.name == "CMakeLists.txt"


def is_test(path):
    return "tests" in path.parts


listed = subprocess.run(
    ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
    cwd=ROOT, check=True, capture_output=True,
).stdout.split(b"\0")
checked, too_long = 0, []
for raw in sorted(set(listed) - {b""}):
    name = os.fsdecode(raw)
    path = pathlib.Path(name)
    if not (ROOT / path).is_file() or not is_code(path) or is_test(path):
        continue
    checked += 1
    lines = len((ROOT / path).read_text(encoding="utf-8").splitlines())
    if lines > OLDER_CODE.get(name, LIMIT):
        too_long.append(f"{name}: {lines} lines")
assert not too_long, f"code files over {LIMIT} lines: {too_long}"
print(f"File layout: {checked} code files within {LIMIT} lines; "
      f"{len(OLDER_CODE)} older files held at their length, tests exempt.")
