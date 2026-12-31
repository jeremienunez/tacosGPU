"""Turn engine outputs into comparable figures, and sessions into a table without private data."""
import csv
import hashlib
import json
import math
import os
import pathlib
import statistics

import campaign as campaigns
from engines import Unreadable, conditions, control as controls, provenance, trial

MS = 1000.0
BENCH_DEFINITION = "tokens after the first / time since the first"
IDENTITY = ("device_model", "browser", "version", "threads", "threads_from")
TIMED, COMPUTED = "timed", "computed"  # how the first token of a pass is known
SUMMARY = ("measures", "valid_measures", "median_rate", "min_rate", "max_rate", "spread",
           "outliers", "rate_definition", "median_first_token_ms", "throttled_passes")
COLUMNS = ("session", "status", "cause", "device", "engine", "backend", "asked_backend", "model", "point",
           *IDENTITY, "model_version", "files_sha256", "prompt_sha256", "prompt_tokens", "prompt_gap",
           "reduced", *SUMMARY, "first_token", "answers", "start", "end", "peaks", "memory_before", "memory_after",
           "gaps", "control", "changed", "fingerprint")


def digest(text):
    return hashlib.sha256(str(text).encode()).hexdigest()


def positive(value):
    return isinstance(value, (int, float)) and math.isfinite(value) and value > 0


def moment(value):
    """A token time: a finite number, never negative. A truth value is not a number."""
    number = isinstance(value, (int, float)) and not isinstance(value, bool)
    return number and math.isfinite(value) and value >= 0


def rate(result):
    """One definition for every engine: tokens after the first, over the time since the first.
    An engine that only gives its own figure keeps the name of its own definition.
    Token times count only when there is one for each token that the engine says it produced.
    One token leaves no interval: there is no rate, whatever the engine gives for its own."""
    times, count = result.get("token_ms"), result["output_tokens"]
    if times is not None:
        if not all(moment(time) for time in times) or sorted(times) != list(times):
            raise Unreadable("token times are not finite, increasing numbers from zero up")
        if len(times) != count:
            raise Unreadable(f"{len(times)} token times for {count} tokens produced")
    if count < 2:
        return None, BENCH_DEFINITION
    if times is None:
        if not positive(result.get("own_rate")):
            raise Unreadable(f"rate {result.get('own_rate')} is not a positive finite number")
        return result["own_rate"], result.get("rate_definition") or "unspecified"
    if not positive(times[-1] - times[0]):
        raise Unreadable("no time passed between the first and the last token")
    return (len(times) - 1) * MS / (times[-1] - times[0]), BENCH_DEFINITION


def measure(result, point):
    """Figures of one pass. A pass that did other work than the point is invalid, with reasons."""
    if result["context"] != point["context"]:
        raise Unreadable(f"engine applied context {result['context']}, "
                         f"the point asks {point['context']}")
    value, definition = rate(result)
    reasons = [f"{name}_tokens is {result[name + '_tokens']}, the point asks {point[name]}"
               for name in ("input", "output") if result[name + "_tokens"] != point[name]]
    reasons += [f"engine reused work: {what}" for what in result.get("reused", [])]
    times = result.get("token_ms")
    return {"valid": not reasons, "verdict": "invalid" if reasons else "measured",
            "cause": "; ".join(reasons), "decode_rate": value, "rate_definition": definition,
            "first_token_ms": times[0] if times else result.get("first_token_ms"),
            "first_token": COMPUTED if result.get("first_token_computed") else TIMED,
            "input_tokens": result["input_tokens"], "output_tokens": result["output_tokens"],
            "backend": result.get("backend") or trial.UNCONFIRMED,
            "answer": public(result.get("answer", ""))}


def summarize(passes, wanted, series):
    """Median and spread over every measure of one session. Warm-ups never count, an
    outlier is kept and named, and fewer valid measures than asked give no median."""
    measures = [entry for entry in passes if entry["role"] == "measure"]
    rates = [entry["decode_rate"] for entry in measures
             if entry.get("valid") and entry.get("decode_rate") is not None]
    firsts = [entry["first_token_ms"] for entry in measures
              if entry.get("valid") and entry.get("first_token_ms") is not None]
    summary = dict.fromkeys(SUMMARY)
    summary.update(measures=len(measures), valid_measures=len(rates), outliers=[],
                   throttled_passes=sum(bool(entry.get("throttled")) for entry in passes),
                   rate_definition=next((e.get("rate_definition") for e in measures), None))
    if not rates or len(rates) < wanted:
        return summary
    middle = statistics.median(rates)
    far = [value for value in rates
           if max(value / middle, middle / value) > series["outlier_ratio"]]
    summary.update(median_rate=middle, min_rate=min(rates), max_rate=max(rates),
                   spread=(max(rates) - min(rates)) / middle, outliers=far,
                   median_first_token_ms=statistics.median(firsts) if firsts else None)
    return summary


def store(path, record):
    """Write a record whole or not at all."""
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(record, indent=1))
    os.replace(temporary, path)


def load(directory):
    """Every session record of a directory, oldest first. A half-written file is not a record."""
    return [json.loads(path.read_text()) for path in sorted(pathlib.Path(directory).glob("*.json"))]


def public(value):
    """A number stays; a text is replaced by its fingerprint and its length."""
    if isinstance(value, (bool, int, float)):
        return value
    text = value if isinstance(value, str) else json.dumps(value, sort_keys=True)
    return f"sha256:{digest(text)} length:{len(text)}"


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
            "cause": record.get("cause", ""), **record["series"],
            "backend": trial.observed(record), "asked_backend": record["series"]["backend"],
            **{name: record["identity"].get(name, "") for name in IDENTITY},
            **provenance.told(record["identity"].get("files", {})),
            **{"prompt_" + name: value for name, value in record["prompt"].items()},
            "reduced": record["reduced"], **{name: record.get(name) for name in SUMMARY},
            "peaks": json.dumps(peaks, sort_keys=True), "answers": " | ".join(answers),
            "first_token": " | ".join(sorted({e["first_token"] for e in record["passes"] if e.get("first_token")})),
            "start": state(record["passes"][:1], "start"), "end": state(record["passes"][-1:], "end"),
            "gaps": conditions.SEPARATOR.join(conditions.gaps(record)), "control": "",
            "memory_before": memory.get("before_bytes"), "memory_after": memory.get("after_bytes"),
            "changed": json.dumps(changed, sort_keys=True), "fingerprint": record["fingerprint"]}
    return {name: line.get(name) for name in COLUMNS}


def state(passes, name):
    """What the sensors gave when a pass started or ended; empty when it was not kept."""
    found = passes[0].get(name) if passes else None
    return json.dumps(found, sort_keys=True) if found else ""


def rows(records, corrections=(), control=None):
    """The table. A correction changes a label of the table, never a record, and is
    refused when its session is absent or does not hold the value it corrects. `control`
    holds the published figures against which each engine's setup is judged."""
    lines = {record["session"]: row(record) for record in records}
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
