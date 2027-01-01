"""The control of an engine's setup: its measure at the control point, held against the
figure its publisher gives on a close chip. Outside the tolerance, every line of that
engine on that device says so; without a comparable figure, every line says that nothing
was verified. The figures are settings of the campaign (control.published.<engine>.<device>:
model, backend, rate, chip, source); they are not part of a series, so adding one changes
no fingerprint."""
import collections

DOUBTFUL, UNVERIFIED, HELD = "doubtful setup", "unverified", "within tolerance"
NO_FIGURE = UNVERIFIED + ": no comparable published figure"
NOT_MEASURED = UNVERIFIED + ": {model} on {backend} is not measured at {point}"
JUDGED = "{verdict}: measured {measured:{figure}}, published {published:{figure}} on {chip}"
FIGURE = ".2f"


def verdict(group, figure, settings):
    """The label of every line of one engine on one device."""
    if not figure:
        return NO_FIGURE
    wanted = {"point": settings["point"], "model": figure["model"], "backend": figure["backend"]}
    rates = [record["median_rate"] for record in group if record["status"] == "complete"
             and all(record["series"][name] == value for name, value in wanted.items())]
    if not rates:
        return NO_FIGURE if not any(record["series"]["model"] == figure["model"] for record in group) \
            else NOT_MEASURED.format(**wanted)
    measured, published = rates[-1], figure["rate"]
    far = max(measured / published, published / measured) > 1 + settings["tolerance"]
    return JUDGED.format(verdict=DOUBTFUL if far else HELD, measured=measured, published=published,
                         figure=FIGURE, chip=figure["chip"])


def marks(records, settings):
    """{session: label} for every record, by campaign, engine and device."""
    groups = collections.defaultdict(list)
    for record in records:
        groups[record.get("campaign"), record["series"]["engine"], record["series"]["device"]].append(record)
    found = {}
    for (_, engine, device), group in groups.items():
        figure = settings["published"].get(engine, {}).get(device)
        found.update(dict.fromkeys((record["session"] for record in group), verdict(group, figure, settings)))
    return found
