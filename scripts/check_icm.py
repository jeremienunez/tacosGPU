#!/usr/bin/env python3
"""Check ICM contracts, local links and gate ordering (not test-result truth)."""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
ICM = ROOT / "icm"
STAGES = (
    ("01_scope", "01-scope"),
    ("02_implementation", "02-implementation"),
    ("03_validation", "03-validation"),
    ("04_delivery", "04-delivery"),
)
errors = []


def require(condition, message):
    if not condition:
        errors.append(message)


def read(path):
    if not path.is_file():
        errors.append(f"Missing file: {path.relative_to(ROOT)}")
        return ""
    return path.read_text(encoding="utf-8")


for folder, _ in STAGES:
    path = ICM / folder / "CONTEXT.md"
    content = read(path)
    for section in ("Inputs", "Process", "Outputs", "Check"):
        require(f"## {section}\n" in content, f"{folder}: missing {section}")

active = read(ICM / "active.md")
ids = re.findall(r"^run_id: ([a-z0-9]+(?:-[a-z0-9]+)*)$", active, re.M)
require(len(ids) == 1, "active.md must have exactly one valid run_id")
run_dirs = sorted(p for p in (ICM / "runs").iterdir() if p.is_dir())
if len(ids) == 1:
    require((ICM / "runs" / ids[0]) in run_dirs, "Active run directory missing")

for run in run_dirs:
    require(re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", run.name), f"Invalid run ID: {run.name}")
    prior_pass = True
    next_stage = "complete"
    for folder, stem in STAGES:
        output = run / f"{stem}.md"
        gate = run / f"{stem}.check.md"
        if output.exists():
            require(prior_pass, f"{run.name}/{output.name}: previous gate not passed")
            require(bool(read(output).strip()), f"{run.name}/{output.name}: empty artifact")
        passed = False
        if gate.exists():
            require(output.is_file(), f"{run.name}/{gate.name}: gate without output")
            gate_text = read(gate)
            lines = gate_text.splitlines()
            first = lines[0] if lines else ""
            require(
                first == "pass" or (first.startswith("fail: ") and bool(first[6:].strip())),
                f"{run.name}/{gate.name}: invalid gate status",
            )
            require(bool("\n".join(lines[1:]).strip()), f"{run.name}/{gate.name}: missing evidence")
            passed = first == "pass"
        if not passed and next_stage == "complete":
            next_stage = folder
        prior_pass = prior_pass and output.is_file() and passed
    if ids == [run.name]:
        print(f"ICM active run: {run.name}; next stage: {next_stage}.")

# Local Markdown links in the context/workflow docs. External URLs are untouched.
docs = list(ICM.rglob("*.md")) + [
    ROOT / name for name in ("AGENTS.md", "CONTEXT.md", "CONTRIBUTING.md", "TODO.md", "CHANGELOG.md")
]
for path in docs:
    for target in re.findall(r"\[[^\]\n]+\]\(([^)\s]+)\)", read(path)):
        if "://" in target or target.startswith(("#", "mailto:")):
            continue
        target = target.split("#", 1)[0]
        dest = (path.parent / target).resolve()
        require(dest.is_relative_to(ROOT) and dest.exists(), f"{path.relative_to(ROOT)}: invalid link {target}")

if errors:
    for error in errors:
        print(f"ICM error: {error}", file=sys.stderr)
    sys.exit(1)
print(f"ICM structure OK: {len(STAGES)} stages, {len(run_dirs)} work item(s), local links valid.")
