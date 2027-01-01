"""The short trial of an engine on a device: does it produce the tokens asked, and on
which backend. An engine is `prepared` only on that proof; the backend written is the one
its output proves, a fallback is refused, and a backend without proof is `unconfirmed`.
The verdicts are kept beside the provenance record, each with the files that it tried; a
campaign reads them before a series, and does not use the verdict of other files.

    python3 -m engines.trial --campaign FILE --device NAME --out DIRECTORY    (from bench/)

With --only ENGINE, that engine alone is tried: the verdicts of the others stay as they are.
"""
import argparse
import json
import pathlib
import re

from . import Unavailable, Unreadable, job as job_of, provenance

PREPARED, NOT_PREPARED, UNCONFIRMED = "prepared", "not prepared", "unconfirmed"
FILE, POINT, SEPARATOR = "trials.json", "trial", "|"
ONCE = ("series.warmups=0", "series.measures=1", "series.reduced_warmups=0",
        "series.reduced_measures=1", "series.attempts=1",
        "series.discard_first_after_install=false", "series.anchor_point=" + POINT)
FALLBACK = "asked {asked}, the output proves {backend}: fallback refused"
TOLD = "asked {asked}, the output says {said}: fallback refused"  # without the backend it fell on
FELL_ON = re.compile(FALLBACK.format(asked=r"\S+", backend=r"(\S+)"))


def proven(job, backend):
    """The backend that an output proves, or None. A fallback is refused where it is read."""
    if backend not in (None, job["backend"]):
        raise Unreadable(FALLBACK.format(asked=job["backend"], backend=backend))
    return backend


def fell_on(cause):
    """The backend that a refused output proved instead of the one asked, or None."""
    found = FELL_ON.search(cause)
    return found and found.group(1)


def observed(record):
    """The backend that the passes of a session prove, as the table writes it. The backend
    asked never stands for it: a pass that proves none, or does not say, is `unconfirmed`."""
    return among(record.get("passes", []), "backend")


def among(passes, name):
    """Every value of `name` that these passes prove, or `unconfirmed`."""
    read = [entry for entry in passes if "output_tokens" in entry or entry.get(name)]
    return " | ".join(sorted({entry.get(name) or UNCONFIRMED for entry in read})) or UNCONFIRMED


def key(item):
    return SEPARATOR.join(item[name] for name in ("engine", "device", "backend", "model", "kv"))


def stored(record):
    path = pathlib.Path(record).with_name(FILE)
    return json.loads(path.read_text()) if path.is_file() else {}


def files_of(record, values):
    """The files that a trial ran, as its session holds them; those of the provenance record
    when it was refused before its session. None when they are not the ones of the record."""
    if record.get("identity"):
        return record["identity"]["files"]
    try:
        return provenance.identity(job_of(record["series"], values))
    except Unavailable:
        return None


def note(job):
    """What a campaign writes about the backend of a series, from its trial. A series
    whose trial failed is refused; the trial itself is not held to an earlier verdict, and
    the verdict of other files, or that names none, says nothing of this series."""
    if job["series"]["point"] == POINT:
        return ""
    entry = stored(job["provenance"]["record"]).get(key(job["series"]))
    if entry and entry.get("files") != provenance.identity(job):
        entry = None
    if entry and entry["status"] != PREPARED:
        raise Unavailable(f"{NOT_PREPARED}: {entry['cause']}")
    confirmed = entry and entry["backend"] == job["backend"]
    return "" if confirmed else f"backend {UNCONFIRMED}"


def sets(values):
    """The settings that turn a campaign into its short trial: one point, one pass."""
    size, anchor = values["trial"], values["points"][values["series"]["anchor_point"]]
    point = {"input": size["input"], "output": size["output"], "context": anchor["context"]}
    return [f"points.{POINT}.{name}={value}" for name, value in point.items()] + list(ONCE)


def verdict(record, values):
    """One line of the trials: status, backend written, cause, tokens produced, files tried."""
    entry = {"status": NOT_PREPARED, "backend": None, "tokens": None, "cause": record.get("cause", ""),
             "when": record.get("began"), "files": files_of(record, values)}
    passes = record.get("passes", [])
    if passes:
        entry["tokens"] = passes[-1].get("output_tokens")
        entry["cause"] = entry["cause"] or passes[-1].get("cause", "")
    if record["status"] != "complete":
        return dict(entry, backend=fell_on(entry["cause"]))
    backend = observed(record)
    return dict(entry, status=PREPARED, backend=backend,
                cause="the output proves no backend" if backend == UNCONFIRMED else "")


def tried(overlay, launch, device, out, only=None, rehearse=False):
    """Run the short trial of the series of `device` that `only` names. Returns their
    sessions, those already complete in `out` too, and the values of the campaign of the trial."""
    import campaign as campaigns
    import run
    overlay = overlay or run.REHEARSAL
    launch = [*launch, *sets(campaigns.load(overlay, launch).values)]
    only = {**(only or {}), "point": POINT}
    campaign = campaigns.load(overlay, launch)
    if rehearse:
        return run.rehearse(out, overlay, launch, device, only=only, known=True)[0], campaign.values
    from . import device as devices
    import thermal
    clock = devices.Clock()
    phone = devices.connect(campaign.values["devices"][device], clock, thermal)
    return run.run(campaign, device, phone, clock, out, only, known=True), campaign.values


def attempt(overlay, launch, device, out, rehearse=False, only=None):
    """Try every engine of `device` once, or the engine `only`, and store the verdicts.
    Returns them by key."""
    import campaign as campaigns
    import run
    record = campaigns.load(overlay or run.REHEARSAL, launch).values["provenance"]["record"]
    if not record:
        raise Unavailable("provenance.record is not set: a trial is kept beside that record")
    made, values = tried(overlay, launch, device, out, {"engine": only} if only else None, rehearse)
    found = {key(entry["series"]): verdict(entry, values) for entry in made}
    path = pathlib.Path(record).with_name(FILE)
    path.write_text(json.dumps({**stored(record), **found}, indent=1, sort_keys=True))
    return found


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--campaign", type=pathlib.Path, required=True)
    parser.add_argument("--set", action="append", default=[], metavar="name=value")
    parser.add_argument("--device", default="oneplus")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="sessions, outside Git")
    parser.add_argument("--only", help="try this engine alone")
    options = parser.parse_args(argv)
    found = attempt(options.campaign, options.set, options.device, options.out, only=options.only)
    for name, entry in found.items():
        print(name, entry["status"], entry["backend"], entry["tokens"], entry["cause"])


if __name__ == "__main__":
    main()
