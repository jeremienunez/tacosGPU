"""Turn sessions into a table without private data."""
import csv
import json
import os
import pathlib

import campaign as campaigns
import compared
from engines import conditions, control as controls, kv_format, provenance, trial
from figures import SUMMARY, public

IDENTITY = ("device_model", "browser", "version", "threads", "threads_from")
MEMORY = ("before", "after", "needed")  # free before and after the other apps are closed, and the need
COLUMNS = ("session", "campaign", "status", "cause", "device", "engine", "backend", "asked_backend", "model",
           "point", "kv", "asked_kv", "pair", "round", "ours", "gain", *IDENTITY, "model_version",
           "files_sha256", "prompt_sha256", "prompt_tokens", "prompt_gap",
           "reduced", *SUMMARY, "first_token", "answers", "start", "end", "peaks", *("memory_" + name for name in MEMORY),
           "gaps", "control", "changed", "fingerprint")


def store(path, record):
    """Write a record whole or not at all."""
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(record, indent=1))
    os.replace(temporary, path)


def load(directory):
    """Every session record of a directory, oldest first. A half-written file is not a record."""
    return [json.loads(path.read_text()) for path in sorted(pathlib.Path(directory).glob("*.json"))]


def row(record):
    """One line of the table, from one session only."""
    peaks = {}
    for entry in record["passes"]:
        for name, value in entry.get("peaks", {}).items():
            peaks[name] = max(value, peaks.get(name, value))
    changed = {name: public(entry["value"]) for name, entry in record["settings"].items()
               if entry["origin"] != "default"}
    memory = record.get("memory", {})
    answers = sorted({entry["answer"] for entry in record["passes"] if entry.get("answer")})
    line = {"session": record["session"], "status": record["status"],
            "campaign": record.get("campaign", ""), "cause": record.get("cause", ""), **record["series"],
            "backend": trial.observed(record), "asked_backend": record["series"]["backend"],
            "kv": kv_format.told(record["passes"]), "asked_kv": record["series"].get("kv", ""),
            **{name: record["identity"].get(name, "") for name in IDENTITY},
            **provenance.told(record["identity"].get("files", {})),
            **{"prompt_" + name: value for name, value in record["prompt"].items()},
            "reduced": record["reduced"], **{name: record.get(name) for name in SUMMARY},
            "peaks": json.dumps(peaks, sort_keys=True), "answers": " | ".join(answers),
            "first_token": " | ".join(sorted({e["first_token"] for e in record["passes"] if e.get("first_token")})),
            "start": state(record["passes"][:1], "start"), "end": state(record["passes"][-1:], "end"),
            "gaps": conditions.SEPARATOR.join(conditions.gaps(record)), "control": "", "ours": "", "gain": "",
            **{"memory_" + name: memory.get(name + "_bytes") for name in MEMORY},
            "changed": json.dumps(changed, sort_keys=True), "fingerprint": record["fingerprint"]}
    return {name: line.get(name) for name in COLUMNS}


def state(passes, name):
    """What the sensors gave when a pass started or ended; empty when it was not kept."""
    found = passes[0].get(name) if passes else None
    return json.dumps(found, sort_keys=True) if found else ""


def rows(records, corrections=(), control=None):
    """The table. A correction changes a label of the table, never a record, and is
    refused when its session is absent or does not hold the value it corrects. `control`
    holds the published figures against which each engine's setup is judged. What a line may
    be compared with is written on it: our line in the same format of cache, and the gain."""
    lines = {record["session"]: row(record) for record in records}
    if len(lines) != len(records):
        raise ValueError("two records bear the name of one session: gather them under different names")
    for name, labels in (("ours", compared.designated(records)), ("gain", compared.gains(records))):
        for session, label in labels.items():
            lines[session][name] = label
    for session, gap in conditions.across(records).items():
        lines[session]["gaps"] = conditions.SEPARATOR.join(filter(None, (lines[session]["gaps"], gap)))
    for session, label in (controls.marks(records, control) if control else {}).items():
        lines[session]["control"] = label
    for fix in corrections:
        line = lines.get(fix["session"])
        if line is None:
            raise ValueError(f"correction for an absent session: {fix['session']}")
        if line[fix["field"]] != fix["recorded"]:
            raise ValueError(f"session {fix['session']} does not record {fix['recorded']!r}")
        line[fix["field"]] = fix["value"]
    return list(lines.values())


def write(lines, path):
    with open(path, "w", newline="") as output:
        writer = csv.DictWriter(output, COLUMNS, lineterminator="\n")
        writer.writeheader()
        writer.writerows(lines)


def forecast(campaign, items):
    """Before launch: how many series and passes, and the longest the engines may run."""
    series = campaign.values["series"]
    return {"series": len(items), "passes": len(items) * (series["warmups"] + series["measures"]),
            "at_most_seconds": len(items) * series["max_seconds"]}


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description="Rebuild the table from the session records.")
    parser.add_argument("sessions", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path)
    parser.add_argument("--corrections", type=pathlib.Path)
    parser.add_argument("--campaign", type=pathlib.Path, help="its control judges each setup")
    parser.add_argument("--set", action="append", default=[], metavar="name=value", help="as at the launch")
    options = parser.parse_args()
    fixes = json.loads(options.corrections.read_text()) if options.corrections else ()
    judge = options.campaign and campaigns.load(options.campaign, options.set).values["control"]
    write(rows(load(options.sessions), fixes, judge), options.output)
