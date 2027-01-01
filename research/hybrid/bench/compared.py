"""What a line of the table may be compared with: our line in the same format of cache, and
the other side of a pair planned in advance. A rate never meets one of another campaign, and
rounds add up only when each side ran the same thing in all of them."""
import collections
import json
import statistics

import pairs
import points
from engines import trial
from engines.conditions import setting

NONE = "none in {kv} at this point"
ALONE = "one session: no gain is announced"
INCONCLUSIVE = "inconclusive: "
GAIN = ("{first} {gap:+.1%} against {second}, {low:+.1%} to {high:+.1%} over {count} paired sessions, "
        "cache in {kv}, leaf {leaf}")
FEW = "{count} paired sessions, the plan asks {least}"
ORDER = "the order of the two sides never alternates"
SIGN = "the gap changes sign between sessions, {low:+.1%} to {high:+.1%}"
SMALL = "a gap of {gap:+.1%}, the plan asks {least:.1%}"
DEFINITIONS = "two definitions of the rate"
SIZED = "the two sides were not given the same sizes"
# What the output of each side must prove: the reason when it does not, and its name in a pass.
PROVED = (("the backend of {side} is not confirmed", "backend"),
          ("the format of the cache of {side} is not confirmed", "kv"))
STATE = "fresh_install"  # a state of the device, not what a side runs


def ours(record):
    return bool(setting(record, f"engines.{record['series']['engine']}.ours"))


def place(record):
    """What two lines share when their rates may stand side by side."""
    item = record["series"]
    model = setting(record, f"models.{item['model']}.stands_for") or item["model"]
    graphics = setting(record, f"backends.{item['backend']}.graphics")
    return record.get("campaign"), item["device"], item["point"], model, graphics, item.get("kv")


def sizes(record):
    """What the point gave to this line; None when it was refused before it had its sizes."""
    return record.get("point") and tuple(record["point"].values())


def designated(records):
    """{session: our complete lines at the same place and of the same sizes}. Nothing is said
    on a line of ours."""
    mine = collections.defaultdict(list)
    for record in records:
        if ours(record) and record["status"] == "complete" and record["series"].get("kv") != points.UNSTATED:
            for given in (sizes(record), None):
                mine[place(record), given].append(record["session"])
    return {record["session"]: "" if ours(record) else " | ".join(mine[place(record), sizes(record)])
            or NONE.format(kv=record["series"].get("kv", points.UNSTATED)) for record in records}


def ran(record):
    """What a side of a pair ran: its settings, its files and version, its sizes."""
    settings = {name: entry["value"] for name, entry in record["settings"].items()}
    identity = {name: value for name, value in record["identity"].items() if name != STATE}
    return json.dumps([settings, identity, record.get("point")], sort_keys=True)


def launched(record):
    return record.get("campaign"), record["series"]["pair"], record["launch"]


def gains(records):
    """{session: what its line may announce}, the same for every session of a pair whose two
    sides ran the same: another version, setting or size is another comparison."""
    found, launches, groups = {}, collections.defaultdict(dict), collections.defaultdict(list)
    for record in records:
        if record["series"].get("pair") and record["identity"]:  # refused before its start, it ran nothing
            launches[launched(record)][record["series"]["side"]] = ran(record)
    for record in records:
        name = record["series"].get("pair")
        if name:
            sides = tuple(sorted(launches[launched(record)].items()))
            groups[record.get("campaign"), name, sides].append(record)
        else:
            found[record["session"]] = ALONE if record["status"] == "complete" else ""
    for (_, name, sides), group in groups.items():
        found.update(dict.fromkeys((record["session"] for record in group), verdict(name, group, dict(sides))))
    return found


def whole(group, sides):
    """The rounds that one launch measured on both sides, in order; the last launch counts. A
    side that changed within its launch does not add up with what it became."""
    found = {}
    for record in group:
        item = record["series"]
        if record["status"] == "complete" and ran(record) == sides[item["side"]]:
            found.setdefault((item["round"], record["launch"]), {})[item["side"]] = record
    last = {number: found[number, launch] for number, launch in sorted(found) if len(found[number, launch]) == 2}
    return [last[number] for number in sorted(last)]


def called(name, record):
    """{side: how the line names it}: its engine, and what else sets it apart from the other."""
    keys = ("engine", "backend", "model")
    first, second = ({key: setting(record, f"pairs.{name}.{side}.{key}") for key in keys}
                     for side in pairs.SIDES)
    told = [key for key in keys if key == "engine" or first[key] != second[key]]
    return {side: " ".join(one[key] for key in told) for side, one in zip(pairs.SIDES, (first, second))}


def verdict(name, group, ran_by):
    """The gain of a pair, or `inconclusive` and everything that is missing."""
    rule, sides, held = group[-1], called(name, group[-1]), whole(group, ran_by)
    least, smallest = (setting(rule, f"gain.{key}") for key in ("sessions", "gap"))
    gaps = [both["first"]["median_rate"] / both["second"]["median_rate"] - 1 for both in held]
    lacks = [FEW.format(count=len(held), least=least)] if len(held) < least else []
    if len(held) > 1 and len({both["first"]["session"] < both["second"]["session"] for both in held}) == 1:
        lacks.append(ORDER)
    if len({record["rate_definition"] for both in held for record in both.values()}) > 1:
        lacks.append(DEFINITIONS)
    if any(sizes(both["first"]) != sizes(both["second"]) for both in held):
        lacks.append(SIZED)
    lacks += [reason.format(side=label) for reason, what in PROVED for side, label in sides.items()
              if any(trial.among(both[side]["passes"], what) != both[side]["series"][what] for both in held)]
    if gaps:
        found = {"gap": statistics.median(gaps), "low": min(gaps), "high": max(gaps)}
        if found["low"] <= 0 <= found["high"]:
            lacks.append(SIGN.format(**found))
        if abs(found["gap"]) < smallest:
            lacks.append(SMALL.format(gap=found["gap"], least=smallest))
    if lacks:
        return INCONCLUSIVE + "; ".join(lacks)
    return GAIN.format(**sides, **found, count=len(held), kv=rule["series"]["kv"],
                       leaf=setting(rule, f"pairs.{name}.leaf"))
