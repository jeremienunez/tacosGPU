#!/usr/bin/env python3
"""Generate the README's two SVGs from TODO.md and Git history."""
import argparse
from datetime import datetime, timezone
from pathlib import Path

from roadmap.tasks import parse, totals
from roadmap.history import snapshots, estimate
from roadmap.render import render

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/assets/readme")
    args = parser.parse_args()
    tasks = parse((ROOT / "TODO.md").read_text(encoding="utf-8"))
    now = datetime.now(timezone.utc).timestamp()
    eta = estimate(tasks, snapshots(ROOT), now)
    args.output.mkdir(parents=True, exist_ok=True)
    for name, mobile in (("progress.svg", False), ("progress-mobile.svg", True)):
        (args.output / name).write_text(render(tasks, eta, mobile), encoding="utf-8")
    print(f"Roadmap: {totals(tasks)}, ETA: {eta}")


if __name__ == "__main__":
    main()
