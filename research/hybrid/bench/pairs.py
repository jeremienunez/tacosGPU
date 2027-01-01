"""Pairs of series planned in the campaign: both sides in each round, and the side that
starts changes from one round to the next. Only a pair may announce a gain (compared.py).

    "pairs": {name: {"device", "point", "leaf", "first": SIDE, "second": SIDE}}
    SIDE = {"engine", "backend", "model", "kv"}

`leaf` names the conjecture that the pair tests, in research/conjectures/tree.json."""
import json
import pathlib

import points

TREE = pathlib.Path(__file__).resolve().parents[2] / "conjectures" / "tree.json"
SIDES, SIDE = ("first", "second"), ("engine", "backend", "model", "kv")
ABOUT = ("device", "point", "leaf")
PLANNED = ("pair", "round", "side")  # what a series of a pair holds that no other has


def rounds(values):
    """The series of every pair, in the order they run."""
    out = []
    for name, plan in values["pairs"].items():
        for number in range(1, values["gain"]["sessions"] + 1):
            for side in SIDES if number % 2 else reversed(SIDES):
                out.append({"device": plan["device"], "point": plan["point"], **plan[side],
                            "pair": name, "round": number, "side": side})
    return out


def combination(item):
    """A series without its place in a pair."""
    return {name: value for name, value in item.items() if name not in PLANNED}


def grouped(items):
    """The series that go together: the two sides of a round, or one series alone."""
    groups = []
    for item in items:
        place = item.get("pair"), item.get("round")
        if groups and item.get("pair") and place == (groups[-1][0].get("pair"), groups[-1][0].get("round")):
            groups[-1].append(item)
        else:
            groups.append([item])
    return groups


def model_class(values, name):
    """The model that a converted or a close one stands for, else the model itself."""
    return values["models"][name].get("stands_for", name)


def leaves():
    """{leaf of the tree: the leaf that took its place, or None while it stands}."""
    return {node["id"]: node.get("revised_by") for node in json.loads(TREE.read_text())["conjectures"]
            if node["kind"] == "leaf"}


def side_faults(values, plan, side):
    """What keeps one side from being measured as the plan asks."""
    asked, device = plan[side], plan["device"]
    entry = values["engines"].get(asked["engine"])
    if entry is None or device not in entry["devices"]:
        yield f"{side}.engine: {asked['engine']!r} is not measured on {device}"
        return
    for group, name in (("backends", "backend"), ("models", "model")):
        if asked[name] not in entry[group]:
            yield f"{side}.{name}: {asked[name]!r} is not in engines.{asked['engine']}.{group}"
    backend, kv, point = asked["backend"], asked["kv"], plan["point"]
    if kv not in points.formats(entry, backend) or kv == points.UNSTATED:
        yield f"{side}.kv: {kv!r} is not a format that engines.{asked['engine']}.kv states"
    if backend in values["backends"] and not points.allowed(values, device, backend, point):
        yield f"{side}: {point} is not given to {backend} on {device}"


def faults(values):
    """What is wrong in the plan of each pair: it must be able to compare something."""
    known = leaves() if values["pairs"] else ()
    for name, plan in values["pairs"].items():
        missing = {*ABOUT, *SIDES} - set(plan) or {
            f"{side}.{key}" for side in SIDES for key in SIDE if key not in plan[side]}
        if missing:
            yield f"pairs.{name}: needs {', '.join(sorted(missing))}"
            continue
        found = [f"{key}: {plan[key]!r} is not declared in {key}s" for key in ("device", "point")
                 if plan[key] not in values[key + "s"]]
        if plan["leaf"] not in known:
            found.append(f"leaf: {plan['leaf']!r} is not a leaf of the tree of conjectures")
        elif known[plan["leaf"]]:
            found.append(f"leaf: {plan['leaf']!r} was refuted, {known[plan['leaf']]!r} took its place")
        if not found:
            found += [fault for side in SIDES for fault in side_faults(values, plan, side)]
        if plan["first"] == plan["second"]:
            found.append("the same series twice")
        elif plan["first"]["kv"] != plan["second"]["kv"]:
            found.append("first.kv and second.kv: two formats of cache do not compare")
        elif not found and len({model_class(values, plan[side]["model"]) for side in SIDES}) > 1:
            found.append("first.model and second.model: neither stands for the other (models.*.stands_for)")
        yield from (f"pairs.{name}.{fault}" for fault in found)
