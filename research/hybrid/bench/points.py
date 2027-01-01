"""Which series each point of a campaign falls on."""

SIZES = ("input", "output", "context")
UNSTATED = "unstated"  # the format of a cache that the entry of its engine does not give


def heavy(point):
    """A point of load is for the graphics processors alone."""
    return bool(point.get("load") or point.get("whole_context"))


def formats(entry, backend):
    """The formats of its cache that an engine is measured in, the one of the whole grid first."""
    return entry.get("kv", {}).get(backend) or [UNSTATED]


def best_graphics(values, entry):
    """The graphics backend that carries an engine under load; None when it has none."""
    return next((name for name in (entry["best"], *entry["backends"])
                 if values["backends"][name]["graphics"]), None)


def allowed(values, device, backend, name):
    """Whether this backend may receive the point on this device. A processor alone never
    receives a long context, whatever asks for it."""
    point = values["points"][name]
    if device not in point.get("devices", values["devices"]):
        return False
    return values["backends"][backend]["graphics"] or not (
        heavy(point) or point["context"] > values["series"]["processor_context_at_most"])


def falls(values, device, entry, backend, kv, name):
    """Whether the grid holds this combination. The best backend, in its first format, goes
    through every point; the others stop at the anchor. Under load, one graphics backend."""
    if not allowed(values, device, backend, name):
        return False
    first = kv == formats(entry, backend)[0]
    if heavy(values["points"][name]):
        return first and backend == best_graphics(values, entry)
    return name == values["series"]["anchor_point"] or (first and backend == entry["best"])


def faults(values):
    """What is wrong in the points themselves."""
    for name, point in values["points"].items():
        whole = point.get("whole_context")
        wanted = {"output"} if whole else set(SIZES)
        if set(SIZES) & set(point) != wanted:
            yield (f"points.{name}: needs {', '.join(size for size in SIZES if size in wanted)}"
                   + (" alone, its file gives the others" if whole else ""))
        elif not whole and point["input"] + point["output"] > point["context"]:
            yield f"points.{name}.input + points.{name}.output exceed points.{name}.context"
        for device in point.get("devices", ()):
            if device not in values["devices"]:
                yield f"points.{name}.devices: {device!r} is not declared in devices"
