"""Read the campaign, apply --set, refuse what is wrong, unroll the series."""
import hashlib
import json
import math
import pathlib

DEFAULTS = pathlib.Path(__file__).with_name("campaign.json")
SEPARATOR = "."
ANY = "*"
TYPES = {"int": int, "number": (int, float), "bool": bool, "text": str, "list": list}
# Read by the campaign as a whole: changing one never changes what a series does.
CAMPAIGN_LEVEL = ("about", "series.anchor_point", "series.rotate_engines")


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


def rule_for(name, rules):
    parts = name.split(SEPARATOR)
    for pattern, rule in rules.items():
        wanted = pattern.split(SEPARATOR)
        if len(wanted) == len(parts) and all(w in (ANY, p) for w, p in zip(wanted, parts)):
            return rule
    return None


def fault_of(name, value, rule):
    if rule is None:
        return f"{name}: unknown setting"
    kind = rule["type"]
    if kind == "any":
        return None
    numeric = kind in ("int", "number")
    if not isinstance(value, TYPES[kind]) or (numeric and isinstance(value, bool)):
        return f"{name}: expected {kind}, got {value!r}"
    if numeric and not math.isfinite(value):
        return f"{name}: expected a finite number"
    if numeric and not rule.get("min", value) <= value <= rule.get("max", value):
        return f"{name}: {value} is outside {rule.get('min')}..{rule.get('max')}"
    if "choices" in rule and value not in rule["choices"]:
        return f"{name}: {value!r} is not one of {rule['choices']}"
    if kind == "list" and len(value) != len({json.dumps(item) for item in value}):
        return f"{name}: an entry is listed twice"
    return None


def assign(tree, name, value):
    *path, last = name.split(SEPARATOR)
    for part in path:
        tree = tree.setdefault(part, {})
        if not isinstance(tree, dict):
            raise Refused([f"{name}: {part} is a value, not a group"])
    tree[last] = value


def cross_checks(values):
    """Rules between settings. Each fault names every key involved."""
    points, engines = values["points"], values["engines"]
    for name, point in points.items():
        if not {"input", "output", "context"} <= set(point):
            yield f"points.{name}: needs input, output and context"
        elif point["input"] + point["output"] > point["context"]:
            yield f"points.{name}.input + points.{name}.output exceed points.{name}.context"
    if values["series"]["anchor_point"] not in points:
        yield "series.anchor_point: not a declared point"
    for small, full in (("reduced_warmups", "warmups"), ("reduced_measures", "measures")):
        if values["series"][small] > values["series"][full]:
            yield f"series.{small}: larger than series.{full}"
    for name, entry in engines.items():
        missing = {"module", "devices", "backends", "best", "models"} - set(entry)
        if missing:
            yield f"engines.{name}: needs {', '.join(sorted(missing))}"
            continue
        if entry["best"] not in entry["backends"]:
            yield f"engines.{name}.best: not in engines.{name}.backends"
        for group, known in (("devices", values["devices"]), ("models", values["models"])):
            for item in entry[group]:
                if item not in known:
                    yield f"engines.{name}.{group}: {item!r} is not declared in {group}"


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
    """Every requested combination once, in a fixed order. Within a device
    the first engine changes from one point to the next."""
    values, out = campaign.values, []
    names = sorted(values["engines"])
    for device in values["devices"]:
        for index, point in enumerate(values["points"]):
            shift = index % len(names) if names and values["series"]["rotate_engines"] else 0
            for engine in names[shift:] + names[:shift]:
                entry = values["engines"][engine]
                if device not in entry["devices"]:
                    continue
                for backend in entry["backends"]:
                    if backend != entry["best"] and point != values["series"]["anchor_point"]:
                        continue
                    out += [{"device": device, "engine": engine, "backend": backend,
                             "model": model, "point": point} for model in entry["models"]]
    return out


def reads(item, campaign):
    """The settings one series reads, with their origin."""
    prefixes = [f"devices.{item['device']}.", f"points.{item['point']}.", "series.", "prompt.",
                "server.", f"engines.{item['engine']}.", f"models.{item['model']}."]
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
