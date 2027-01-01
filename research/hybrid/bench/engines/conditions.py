"""What a series did not hold of its point. Each gap is written on the line of the series,
with the value asked and the value obtained; a line without a gap held the conditions.
Everything is read from the session records, so the table can be built again from them.

Settings of an engine entry that declare a gap (options): own_prompt (the tool fills the
prompt itself: say with what), fixed_context (the size held by the model file) and
dynamic_context (no window to set)."""
import collections

import thermal
from points import SIZES

GAP = "{what}: asked {asked}, obtained {obtained}"
SEPARATOR = "; "
SHORT = 12  # characters of a fingerprint shown in a gap
COUNTS = (("input", "tokens read"), ("output", "tokens produced"))
START = "thermal.start."


def setting(record, name):
    entry = record["settings"].get(name)
    return None if entry is None else entry["value"]


def declared(record, name):
    return setting(record, f"engines.{record['series']['engine']}.options.{name}")


def start(record):
    """Gaps between the state of the device when the first pass started and the start rule."""
    rules = collections.defaultdict(dict)
    for name, entry in record["settings"].items():
        if name.startswith(START):
            sensor, how = name[len(START):].split(".")
            rules[sensor][how] = entry["value"]
    if not rules or not record["passes"]:
        return []
    state = record["passes"][0].get("start")
    if state is None:
        return [GAP.format(what="start state", asked=", ".join(sorted(rules)), obtained="not recorded")]
    return [GAP.format(what=f"start {sensor}", obtained=state.get(sensor),
                       asked=" and ".join(f"{how} {limit}" for how, limit in sorted(rule.items())))
            for sensor, rule in sorted(rules.items())
            if not (thermal.readable(state.get(sensor)) and thermal.holds(state[sensor], rule))]


def gaps(record):
    """The gaps of one session, from its own record."""
    item, prompt, found = record["series"], record["prompt"], []
    if prompt["sha256"] is None:  # refused before its prompt was cut: it held nothing
        return found
    point = record.get("point") or {name: setting(record, f"points.{item['point']}.{name}") for name in SIZES}
    own = declared(record, "own_prompt")
    if own:
        found.append(GAP.format(what="prompt", obtained=own,
                                asked=f"the public text ({prompt['sha256'][:SHORT]})"))
    elif prompt["gap"]:
        found.append(GAP.format(what="prompt tokens", asked=prompt["tokens"] - prompt["gap"],
                                obtained=prompt["tokens"]))
    fixed = declared(record, "fixed_context")
    if fixed not in (None, point["context"]):
        found.append(GAP.format(what="context", asked=point["context"],
                                obtained=f"{fixed}, fixed by the model file"))
    elif declared(record, "dynamic_context"):
        found.append(GAP.format(what="context", asked=point["context"], obtained="no window to set"))
    for name, what in COUNTS:
        got = sorted({entry[name + "_tokens"] for entry in record["passes"]
                      if entry.get(name + "_tokens") not in (None, point[name])})
        if got:
            found.append(GAP.format(what=what, asked=point[name], obtained=", ".join(map(str, got))))
    return found + start(record)


def across(records):
    """{session: gap} among the series of one campaign, one device and one point that share a
    vocabulary: a prompt that is not the one most of them received. The point whose sizes the
    file of the model decides asks a prompt of each file: its own sizes are part of the group."""
    groups = collections.defaultdict(list)
    for record in records:
        item = record["series"]
        if record["prompt"]["sha256"] is None:
            continue
        vocabulary = setting(record, f"models.{item['model']}.vocabulary")
        sizes = tuple((record.get("point") or {}).values())
        groups[record.get("campaign"), item["device"], item["point"], vocabulary, sizes].append(record)
    found = {}
    for group in groups.values():
        asked = collections.Counter(record["prompt"]["sha256"] for record in group).most_common(1)[0][0]
        found.update({record["session"]: GAP.format(what="prompt", asked=asked[:SHORT],
                                                    obtained=record["prompt"]["sha256"][:SHORT])
                      for record in group if record["prompt"]["sha256"] != asked})
    return found
