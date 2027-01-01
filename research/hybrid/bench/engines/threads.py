"""The number of threads of a series, chosen by a short trial of each number proposed
(trial.threads). The fastest is kept for the whole series, the smallest on a tie. Each
trial is recorded, a number that the engine refuses too. The choices are kept beside the
provenance record, like the trials, with the files that were tried; a campaign reads them,
and each line says whether its number comes from that trial or from the entry of the engine.
A trial launched again in its directory ranks the numbers already timed there with the new.

    python3 -m engines.threads --campaign FILE --device NAME --out DIRECTORY    (from bench/)
"""
import argparse
import json
import pathlib

from . import Unavailable, provenance, trial

FILE, OPTION = "threads.json", "engines.{engine}.options.threads"
TRIAL, ENTRY = "trial", "entry"  # where the number of a line comes from
OWN = ("threads", "threads_from", "fresh_install")  # what the identity of a trial says of itself alone


def stored(record):
    path = pathlib.Path(record).with_name(FILE)
    return json.loads(path.read_text()) if path.is_file() else {}


def told(job):
    """What the line of a series says of its threads: the number its trial kept for the same
    files, else the number of the engine entry. A trial is held to the number it is trying."""
    own, record = job["options"].get("threads"), job["provenance"].get("record")
    if own is None:
        return {}
    kept = None
    if record and job["series"]["point"] != trial.POINT:
        choice = stored(record).get(trial.key(job["series"]), {})
        kept = choice.get("kept") if choice.get("files") == provenance.identity(job) else None
    return {"threads": own if kept is None else kept, "threads_from": ENTRY if kept is None else TRIAL}


def chosen(job):
    """The number an engine module passes to its program."""
    found = told(job)
    if not found:
        raise Unavailable(f"engines.{job['series']['engine']}.options.threads is not set")
    return found["threads"]


def choose(trials):
    """The fastest number, the smallest on a tie; None when no number gave a rate."""
    rated = [one for one in trials if one["rate"] is not None]
    return min(rated, key=lambda one: (-one["rate"], one["threads"]))["threads"] if rated else None


def told_of(count, one):
    """One trial as the choices keep it."""
    return {"threads": count, "status": one["status"], "cause": one.get("cause", ""),
            "rate": one.get("median_rate"), "session": one.get("session")}


def configuration(record):
    """What two trials share to be ranked together: everything but the number of threads."""
    option = OPTION.format(engine=record["series"]["engine"])
    settings = {name: entry["value"] for name, entry in record["settings"].items() if name != option}
    identity = {name: value for name, value in record["identity"].items() if name not in OWN}
    return json.dumps([record["series"], settings, identity], sort_keys=True)


def candidates(tried, before, sessions):
    """Every trial of one series to rank: the complete ones that `sessions` holds under the
    configuration of this launch, and those of this launch. When every number is refused no
    session tells that configuration: the trials kept before for the same files stay."""
    import table
    alike = {configuration(one) for _, one, _ in tried if one.get("identity")}
    if alike:
        option = OPTION.format(engine=tried[0][1]["series"]["engine"])
        timed = [told_of(one["settings"][option]["value"], one) for one in table.load(sessions)
                 if one["status"] == "complete" and configuration(one) in alike]
    else:
        timed = before.get("trials", []) if before.get("files") == tried[-1][2] else []
    timed = {one["threads"]: one for one in timed}
    new = {count: told_of(count, one) for count, one, _ in tried}
    return [one for count, one in timed.items() if count not in new] + [
        timed.get(count, one) for count, one in new.items()]  # a refusal does not hide a time


def attempt(overlay, launch, device, out, rehearse=False):
    """Try each number proposed on every engine of `device` that takes one, and rank them with
    those already recorded in `out`. Returns the choices by series, and stores them."""
    import campaign as campaigns
    import run
    base = campaigns.load(overlay or run.REHEARSAL, launch)
    record = base.values["provenance"]["record"]
    if not record:
        raise Unavailable("provenance.record is not set: the choices are kept beside that record")
    found = {}
    for name, entry in sorted(base.values["engines"].items()):
        if device not in entry["devices"] or not entry.get("options", {}).get("threads"):
            continue
        prefix = OPTION.format(engine=name) + "="
        others = [text for text in launch if not text.startswith(prefix)]
        for count in base.values["trial"]["threads"]:
            try:
                made, values = trial.tried(overlay, [*others, f"{prefix}{count}"], device, out,
                                           {"engine": name}, rehearse)
            except campaigns.Refused as refusal:  # a number outside the bounds of the campaign
                values = base.values
                made = [{"series": item, "status": "refused", "cause": str(refusal)}
                        for item in campaigns.series(base) if (item["engine"], item["device"],
                        item["point"]) == (name, device, base.values["series"]["anchor_point"])]
            for one in made:
                found.setdefault(trial.key(one["series"]), []).append((count, one, trial.files_of(one, values)))
    choices, before = {}, stored(record)
    for key, tried in found.items():
        trials = candidates(tried, before.get(key, {}), pathlib.Path(out) / "sessions")
        choices[key] = {"kept": choose(trials), "trials": trials, "files": tried[-1][2]}
    path = pathlib.Path(record).with_name(FILE)
    path.write_text(json.dumps({**before, **choices}, indent=1, sort_keys=True))
    return choices


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--campaign", type=pathlib.Path, required=True)
    parser.add_argument("--set", action="append", default=[], metavar="name=value")
    parser.add_argument("--device", default="oneplus")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="sessions, outside Git")
    options = parser.parse_args(argv)
    for name, entry in attempt(options.campaign, options.set, options.device, options.out).items():
        print(name, "kept", entry["kept"], " ".join(
            f"{one['threads']}:{one['rate'] and round(one['rate'], 2)}" for one in entry["trials"]))


if __name__ == "__main__":
    main()
