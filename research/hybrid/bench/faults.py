"""What is wrong in a campaign: each fault names every key involved."""
import json
import math

import pairs
import points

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
    yield from points.faults(values)
    if values["series"]["anchor_point"] not in values["points"]:
        yield "series.anchor_point: not a declared point"
    for small, full in (("reduced_warmups", "warmups"), ("reduced_measures", "measures")):
        if values["series"][small] > values["series"][full]:
            yield f"series.{small}: larger than series.{full}"
    for name, model in values["models"].items():
        if model.get("stands_for", name) not in values["models"]:
            yield f"models.{name}.stands_for: {model['stands_for']!r} is not declared in models"
    wrong = [fault for name, entry in values["engines"].items() for fault in of_engine(values, name, entry)]
    yield from wrong or pairs.faults(values)  # a pair is read on entries that hold


def of_engine(values, name, entry):
    """What is wrong in one engine entry, seen with the devices, the models and the formats."""
    missing = {"module", "devices", "backends", "best", "models"} - set(entry)
    if missing:
        yield f"engines.{name}: needs {', '.join(sorted(missing))}"
        return
    if entry["best"] not in entry["backends"]:
        yield f"engines.{name}.best: not in engines.{name}.backends"
    for group in ("devices", "models", "backends"):
        for item in entry[group]:
            if item not in values[group]:
                yield f"engines.{name}.{group}: {item!r} is not declared in {group}"
    for model in entry["models"]:
        kept = values["models"].get(model, {}).get("devices", entry["devices"])
        for device in entry["devices"]:
            if device not in kept:
                yield f"engines.{name}: {model} is not measured on {device} (models.{model}.devices)"
    told = entry.get("options", {}).get("kv_arguments", {})
    if told and entry.get("browser"):  # they would be arguments of the browser, not of the engine
        yield f"engines.{name}.options.kv_arguments: a page receives no argument"
    for backend, formats in entry.get("kv", {}).items():
        if backend not in entry["backends"]:
            yield f"engines.{name}.kv.{backend}: not in engines.{name}.backends"
        for kv in formats:
            if kv not in values["kv_formats"]:
                yield f"engines.{name}.kv.{backend}: {kv!r} is not declared in kv_formats"
            elif len(formats) > 1 and kv not in told:  # else two lines would hold the same run
                yield f"engines.{name}.options.kv_arguments: nothing asks the engine for {kv}"
