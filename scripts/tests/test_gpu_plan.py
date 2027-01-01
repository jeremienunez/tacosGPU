"""The record of the execution plan, judged on its own: the plan that the 1.7B had before,
totals that are the sum of their lines, and the growth of a text on drawn cards. No Rust
code runs and no card is asked. Needs Python 3.9 and nothing else.
"""
import random
import re
import sys
from pathlib import Path
from types import SimpleNamespace

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import gpu_plan  # noqa: E402
from gpu_growth import FULL, GROWN, WHOLE, Cache, Card, rounded  # noqa: E402

RECORD = SCRIPTS.parent / "fixtures" / "hybrid" / "gpu_plan.tsv"
# The plan of the 1.7B before this record: crates/tacosgpu-web/src/resident.rs.
BEFORE = {"arena": 786_432, "turns": 262_144, "gains": 495_616, "reader": 36,
          "tables": 241_861_536, "keys and values": 117_440_512, "whole": 360_846_312}
CARDS, SEED = 4_000, 20270101


def named(fields):
    return dict(field.split("=", 1) for field in fields if "=" in field)


def lines_of(what, model):
    for line in RECORD.read_text(encoding="utf-8").splitlines():
        fields = line.split("\t")
        if fields[:2] == [what, model]:
            yield fields[2:]


def settings():
    """What the record says it was written with."""
    line = next(line for line in RECORD.read_text(encoding="utf-8").splitlines()
                if line.startswith("settings\t"))
    given = named(line.split("\t"))
    return SimpleNamespace(contexts=[int(c) for c in given["contexts"].split(",")],
                           steps=int(given["steps"]), lanes=int(given["lanes"]),
                           prompt=int(given["prompt"]))


def check_record():
    assert RECORD.read_text(encoding="utf-8").splitlines() == gpu_plan.build(settings())


def check_plan_before():
    """At the 512 places of its first kernels, the 1.7B keeps its sizes."""
    buffers = {name: named(rest) for name, *rest in lines_of("buffer", "1.7b")}
    first = next(named(rest) for context, *rest in lines_of("context", "1.7b") if context == "512")
    place = next(named(rest) for rest in lines_of("place", "1.7b"))
    found = {"arena": int(first["arena"]), "turns": int(first["turns"]),
             "gains": int(buffers["gains"]["bytes"]), "reader": int(buffers["reader"]["bytes"]),
             "tables": sum(int(b["count"]) * int(b["bytes"]) for name, b in buffers.items()
                           if name not in ("gains", "reader")),
             "keys and values": 512 * int(place["bytes"]) * int(place["blocks"]),
             "whole": int(first["whole"])}
    assert found == BEFORE, found


def check_totals():
    """Each total is the sum of its lines, and nothing is left out of it."""
    for model in (gpu_plan.DENSE, *gpu_plan.HYBRID):
        buffers = [named(rest) for _, *rest in lines_of("buffer", model)]
        still = sum(int(b["count"]) * int(b["bytes"]) for b in buffers)
        place = next(named(rest) for rest in lines_of("place", model))
        for context, *rest in lines_of("context", model):
            own = named(rest)
            fixed, whole = int(own.pop("fixed")), int(own.pop("whole"))
            assert fixed == still + sum(map(int, own.values())), (model, context)
            places = rounded(int(context), int(place["step"]))
            assert whole == fixed + places * int(place["bytes"]) * int(place["blocks"]), (model, context)


def check_kernels():
    """Every call has its kernel, every kernel but those of several pieces has its call, and
    no memory of a group follows the context."""
    for model in (gpu_plan.DENSE, *gpu_plan.HYBRID):
        kernels = {name: named(rest) for name, *rest in lines_of("kernel", model)}
        called = {re.sub("^pack$", "quantize", call.split("@")[0])
                  for _, calls in lines_of("calls", model) for call in calls.split(" ")}
        assert called <= set(kernels), (model, called - set(kernels))
        assert set(kernels) - called <= {"score", "share", "mix", "prepareF32"}, (model, set(kernels) - called)
        limits = next(named(rest) for rest in lines_of("limits", model))
        assert int(limits["memory"]) == max(int(kernel["memory"]) for kernel in kernels.values())


def check_binds():
    """Every call says what it is given: as many buffers as its kernel binds, none of them
    twice, all of them in the record, and none of the record left unused but the readers."""
    for model in (gpu_plan.DENSE, *gpu_plan.HYBRID):
        kernels = {name: named(rest) for name, *rest in lines_of("kernel", model)}
        calls = {part: [call.split("@")[0] for call in rest.split(" ")] for part, rest in lines_of("calls", model)}
        calls["pieces"] = ["score", "share", "mix"]
        first = next(named(rest) for _, *rest in lines_of("context", model))
        held = {name for name, *_ in lines_of("buffer", model)} | set(first) - {"fixed", "whole"} | {"kv"}
        used = set()
        for part, binds in lines_of("binds", model):
            given = [bind.split("=", 1) for bind in binds.split(" ")]
            assert [kernel for kernel, _ in given] == calls.pop(part), (model, part)
            for kernel, buffers in given:
                places, names = zip(*(buffer.split(":", 1) for buffer in buffers.split(",")))
                wanted = int(kernels["quantize" if kernel == "pack" else kernel]["bindings"])
                assert len(set(places)) == len(set(names)) == len(places) == wanted, (model, part, kernel)
                used |= set(names)
        assert not calls and used == held - {"reader"}, (model, calls, used ^ held)


def check_growth():
    """On drawn cards: never past the room, every block the same, twice as many places at most,
    and a text that stops short only when the card has no room for one step more."""
    drawn = random.Random(SEED)
    for _ in range(CARDS):
        blocks, step, place = drawn.choice((1, 2, 8, 28)), drawn.choice((1, 32)), drawn.choice((4, 8))
        context, fixed = drawn.randint(1, 3_000), drawn.randint(0, 500)
        whole = fixed + blocks * rounded(context, step) * place
        room = drawn.choice((None, whole, whole + drawn.randint(0, 2_000), drawn.randint(fixed, whole)))
        cache = Cache(Card(fixed, room), blocks, context, place, drawn.randint(step, 1_500), step)
        if not cache.open(drawn.randint(1, context)):
            assert room is not None and room < whole and cache.card.used == fixed
            continue
        came = GROWN
        while came == GROWN:
            before = cache.held()
            came, copied = cache.grow()
            assert all(sum(block) == cache.held() for block in cache.blocks)
            assert all(0 < piece <= cache.piece and piece % step == 0
                       for block in cache.blocks for piece in block)
            assert cache.card.used == fixed + blocks * cache.held() * place
            assert room is None or cache.card.peak <= room
            assert copied <= before * len(cache.asks)
            assert (before < cache.held() <= 2 * before) == (came == GROWN)
        if came == WHOLE:
            assert cache.held() == rounded(context, step)
        else:
            assert came == FULL and room < whole and cache.card.used + blocks * step * place > room


if __name__ == "__main__":
    checks = [(name, check) for name, check in list(globals().items()) if name.startswith("check_")]
    for name, check in checks:
        check()
        print(f"{name[6:].replace('_', ' ')}: ok")
