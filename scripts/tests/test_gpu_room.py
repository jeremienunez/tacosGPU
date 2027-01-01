"""The record of the keys and values that follow a text, judged on its own: its first places, its
steps and its totals. No Rust code runs and no card is asked. Needs Python 3.9 and nothing else.
"""
import sys
from pathlib import Path
from types import SimpleNamespace

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import gpu_plan  # noqa: E402
import gpu_room  # noqa: E402

RECORD = SCRIPTS.parent / "crates" / "tacosgpu-gpu" / "tests" / "records" / "room.tsv"
LINES = RECORD.read_text(encoding="utf-8").splitlines()


def named(line):
    return dict(field.split("=", 1) for field in line.split("\t") if "=" in field)


GIVEN = named(next(line for line in LINES if line.startswith("settings\t")))
SETTINGS = SimpleNamespace(contexts=[int(one) for one in GIVEN["prompts"].split(",")],
                           steps=int(GIVEN["steps"]), lanes=int(GIVEN["lanes"]))


def texts():
    """(plan, prompt, its steps) for each text of the record."""
    for name in (gpu_plan.DENSE, *gpu_plan.HYBRID):
        plan = gpu_plan.Plan(name, SETTINGS)
        lines = [named(line) for line in LINES if line.startswith(f"room\t{name}\t")]
        assert lines, name
        for prompt in sorted({int(line["prompt"]) for line in lines}):
            yield plan, prompt, [line for line in lines if int(line["prompt"]) == prompt]


def check_record():
    assert LINES == gpu_room.build(SETTINGS)


def check_places():
    """A text starts with its prompt, goes to twice as many places, and ends with its context."""
    for plan, prompt, steps in texts():
        rooms = [int(step["places"]) for step in steps]
        assert prompt <= rooms[0] < prompt + plan.step, (prompt, rooms)
        assert all(after == min(2 * before, rooms[-1]) for before, after in zip(rooms, rooms[1:]))
        assert plan.trained <= rooms[-1] < plan.trained + plan.step, rooms


def check_pieces():
    """No piece is larger than a binding, all but the last are as large, and none is lost."""
    for plan, prompt, steps in texts():
        held = []
        for step in steps:
            added, copied = [int(one) for one in step["added"].split(",")], int(step["copied"])
            if copied:
                assert held.pop() == copied, (prompt, step)
                added[0] += copied
            held += added
            assert sum(held) == int(step["places"]), (prompt, step)
            assert all(piece == plan.piece for piece in held[:-1]) and held[-1] <= plan.piece


def check_totals():
    """Only the keys and values change, and the last total is the one of the whole context."""
    for plan, prompt, steps in texts():
        token = plan.blocks * plan.place
        apart = {int(step["total"]) - int(step["places"]) * token for step in steps}
        assert apart == {plan.fixed(plan.trained)}, (prompt, apart)


if __name__ == "__main__":
    checks = [(name, check) for name, check in list(globals().items()) if name.startswith("check_")]
    for name, check in checks:
        check()
        print(f"{name[6:].replace('_', ' ')}: ok")
