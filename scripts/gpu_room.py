#!/usr/bin/env python3
"""Record how the keys and values of each pinned model follow a text on a graphics card.

    gpu_room.py --prompts 1,1000,100000 --steps 8 --lanes 16
                (--write|--check) crates/tacosgpu-gpu/tests/records/room.tsv

A text starts with the places of its prompt. Each time that they are full, every block goes to
twice as many: new pieces go after those it has, and when its last one was not as large as it can
be, the first of them fills it up and both are copied into one. One line for each of these steps:
the places that a block holds then, those of each piece that it puts after the others, the places
copied, and the bytes of the card once the step is done. A prompt longer than the context is left
out.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import argparse
import sys
from pathlib import Path

import gpu_plan
from hybrid_memory import context_list

HEADER = ("# How the keys and values of each pinned model follow a text on a card.",
          "# Written by scripts/gpu_room.py, which describes the lines: do not edit by hand.")


def pieces(room, largest):
    """The places of each piece when a card had room for every copy."""
    return [largest] * (room // largest) + [room % largest] * (room % largest > 0)


def rooms(prompt, step, whole):
    """What a block holds when the text starts, then each time that it has grown."""
    room = min(-(-prompt // step) * step, whole)
    yield room
    while room < whole:
        room = min(2 * room, whole)
        yield room


def steps(plan, prompt):
    """(room, places of the pieces added, places copied) from the prompt on."""
    whole, before = -(-plan.trained // plan.step) * plan.step, []
    for room in rooms(prompt, plan.step, whole):
        after = pieces(room, plan.piece)
        # The pieces that are as large as they can be stay where they are.
        kept = before.count(plan.piece)
        copied, added = sum(before[kept:]), after[kept:]
        added[0] -= copied
        yield room, added, copied
        before = after


def build(settings):
    lines = [*HEADER, gpu_plan.line("settings", prompts=",".join(map(str, settings.contexts)),
                                    steps=settings.steps, lanes=settings.lanes)]
    for name in (gpu_plan.DENSE, *gpu_plan.HYBRID):
        plan = gpu_plan.Plan(name, settings)
        fixed = plan.fixed(plan.trained)
        for prompt in (prompt for prompt in settings.contexts if prompt <= plan.trained):
            for room, added, copied in steps(plan, prompt):
                lines.append(gpu_plan.line(
                    "room", name, prompt=prompt, places=room, added=",".join(map(str, added)),
                    copied=copied,
                    total=fixed + room * plan.blocks * plan.place))
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--prompts", dest="contexts", type=context_list, required=True,
                        metavar="LIST")
    for name in ("steps", "lanes"):
        parser.add_argument(f"--{name}", type=int, required=True, metavar="N")
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--write", action="store_true")
    what.add_argument("--check", action="store_true")
    parser.add_argument("record", type=Path)
    options = parser.parse_args()
    lines = build(options)
    if options.check:
        return gpu_plan.check(options.record, lines)
    options.record.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"gpu_room.py: {len(lines)} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
