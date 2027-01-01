"""What is wrong in a campaign: each fault names every key involved."""
import json
import math

SEPARATOR = "."
ANY = "*"
TYPES = {"int": int, "number": (int, float), "bool": bool, "text": str, "list": list}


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
