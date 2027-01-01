"""Read the campaign, apply --set, refuse what is wrong, unroll the series."""
import hashlib
import json
import pathlib

import pairs
import points
from faults import SEPARATOR, cross_checks, fault_of, rule_for

DEFAULTS = pathlib.Path(__file__).with_name("campaign.json")
# Read by the campaign as a whole: changing one never changes what a series does.
CAMPAIGN_LEVEL = ("about", "series.anchor_point", "series.rotate_engines", "series.processor_context_at_most")


class Refused(Exception):
    """A campaign that must not start. `faults` names every key at fault."""

    def __init__(self, faults):
        super().__init__("; ".join(faults))
        self.faults = list(faults)


class Campaign:
    def __init__(self, values, origins):
        self.values, self.origins = values, origins

    def get(self, name):
        node = self.values
        for part in name.split(SEPARATOR):
            node = node[part]
        return node


def read(path):
    """Parse one JSON file and refuse a key written twice."""
    def pairs(items):
        keys = [key for key, _ in items]
        twice = sorted({key for key in keys if keys.count(key) > 1})
        if twice:
            raise Refused([f"{key}: written twice in {pathlib.Path(path).name}" for key in twice])
        return dict(items)
    return json.loads(pathlib.Path(path).read_text(), object_pairs_hook=pairs)


def leaves(tree, prefix=""):
    """Dotted name of every value. A list is one value."""
    for key, value in tree.items():
        if isinstance(value, dict):
            yield from leaves(value, prefix + key + SEPARATOR)
        else:
            yield prefix + key, value


def assign(tree, name, value):
    *path, last = name.split(SEPARATOR)
    for part in path:
        tree = tree.setdefault(part, {})
        if not isinstance(tree, dict):
            raise Refused([f"{name}: {part} is a value, not a group"])
    tree[last] = value


def load(overlay=None, sets=(), base=DEFAULTS):
    """Defaults, then a campaign file or tree, then --set. Raises Refused."""
    values = read(base)
    origins = {name: "default" for name, _ in leaves(values)}
    faults, seen = [], set()
    if overlay is not None:
        tree = overlay if isinstance(overlay, dict) else read(overlay)
        for name, value in leaves(tree):
            assign(values, name, value)
            origins[name] = "file"
    for text in sets:
        name, equals, raw = text.partition("=")
        if not equals or not name:
            faults.append(f"{text}: expected name=value")
        elif name in seen:
            faults.append(f"{name}: given twice")
        elif name.split(SEPARATOR)[0] == "rules":
            faults.append(f"{name}: rules cannot be changed at launch")
        else:
            try:
                value = json.loads(raw)
            except ValueError:
                value = raw
            assign(values, name, value)
            origins[name] = "launch"
        seen.add(name)
    rules = values.pop("rules")
    for name, value in leaves(values):
        fault = fault_of(name, value, rule_for(name, rules))
        if fault:
            faults.append(fault)
    try:
        for fault in cross_checks(values):
            faults.append(fault)
    except (AttributeError, KeyError, TypeError):
        pass  # a fault above already names the malformed entry
    if faults:
        raise Refused(faults)
    return Campaign(values, {n: o for n, o in origins.items() if not n.startswith("rules.")})


def series(campaign):
    """Every requested combination once, in a fixed order, then the rounds of each pair: a
    combination that a pair holds is measured there alone. Within a device the first engine
    changes from one point to the next."""
    values, out = campaign.values, []
    names, planned = sorted(values["engines"]), pairs.rounds(values)
    held = [pairs.combination(item) for item in planned]
    for device in values["devices"]:
        for index, point in enumerate(values["points"]):
            shift = index % len(names) if names and values["series"]["rotate_engines"] else 0
            for engine in names[shift:] + names[:shift]:
                entry = values["engines"][engine]
                if device not in entry["devices"]:
                    continue
                out += [{"device": device, "engine": engine, "backend": backend, "model": model,
                         "kv": kv, "point": point}
                        for backend in entry["backends"] for kv in points.formats(entry, backend)
                        if points.falls(values, device, entry, backend, kv, point) for model in entry["models"]]
    return [item for item in out if item not in held] + planned


def reads(item, campaign):
    """The settings one series reads, with their origin."""
    prefixes = [f"devices.{item['device']}.", f"points.{item['point']}.", "series.", "prompt.",
                "server.", f"engines.{item['engine']}.", f"models.{item['model']}.",
                f"backends.{item['backend']}.", f"kv_formats.{item['kv']}."]
    if item.get("pair"):  # its plan and its rule are part of it: neither changes once it is measured
        prefixes += [f"pairs.{item['pair']}.", "gain."]
    if campaign.values["devices"][item["device"]]["kind"] == "phone":
        prefixes.append("thermal.")
    return {name: {"value": value, "origin": campaign.origins.get(name, "default")}
            for name, value in leaves(campaign.values)
            if name.startswith(tuple(prefixes)) and name not in CAMPAIGN_LEVEL}


def fingerprint(item, campaign, identity):
    """Same series, settings, model, engine, browser and prompt identifiers: same fingerprint."""
    settings = {name: entry["value"] for name, entry in reads(item, campaign).items()}
    text = json.dumps({"series": item, "settings": settings, "identity": identity}, sort_keys=True)
    return hashlib.sha256(text.encode()).hexdigest()
