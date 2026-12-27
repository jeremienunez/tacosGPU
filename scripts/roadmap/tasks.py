"""Read explicit, stable task markers from the authoritative TODO checklist."""
from dataclasses import dataclass
import re

MARKER = re.compile(r"^- \[([ xX])\] <!-- eta:(S[0-6])/([a-z0-9-]+):([1-9][0-9]?) --> ")
STAGES = tuple(f"S{i}" for i in range(7))
WEIGHTS = {1, 2, 3, 5, 8}


@dataclass(frozen=True)
class Task:
    stage: str
    key: str
    weight: int
    done: bool


def parse(text):
    tasks = {}
    for number, line in enumerate(text.splitlines(), 1):
        if "<!-- eta:" not in line:
            continue
        match = MARKER.match(line)
        if not match or line.count("<!-- eta:") != 1:
            raise ValueError(f"TODO line {number}: invalid ETA marker")
        checked, stage, key, weight = match.groups()
        weight = int(weight)
        if key in tasks or weight not in WEIGHTS:
            raise ValueError(f"TODO line {number}: duplicate ID or invalid weight")
        tasks[key] = Task(stage, key, weight, checked.lower() == "x")
    if {task.stage for task in tasks.values()} != set(STAGES):
        raise ValueError("ETA markers must cover S0 through S6")
    return tasks


def scope(tasks):
    return {key: (task.stage, task.weight) for key, task in tasks.items()}


def totals(tasks, stage=None):
    selected = [task for task in tasks.values() if stage is None or task.stage == stage]
    return sum(t.weight for t in selected if t.done), sum(t.weight for t in selected)
