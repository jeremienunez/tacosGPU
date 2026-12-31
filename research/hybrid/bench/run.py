"""Run the series of a campaign on one device. Each attempt is one session, recorded once."""
import argparse
import json
import pathlib

import campaign as campaigns
import engines
import prompts
import table
import thermal
from engines import device as devices
from engines import plan as plans
from engines import factice, leftovers, provenance, trial

RETRIED = ("incomplete", "interrupted")  # run again, up to series.attempts in one launch
STOPPED = ("interrupted", "abandoned")  # the engine was stopped: it left no output to read
ENDS_SERIES = (*STOPPED, "unmeasured")
ONCE = ("fresh_install",)  # true once after an install: how a series is run, not which one it is
MARK_LENGTH = 12
REHEARSAL = pathlib.Path(__file__).parent / "engines" / "factice.json"
BROKEN_OUTPUT = (engines.Unreadable, KeyError, ValueError, IndexError)


def one_pass(module, job, session, watch, role, index, log, left):
    """Run one pass, for `left` seconds at most: the time that the series still has."""
    clock = session.clock
    session.pass_index, watch.peaks, watch.first = index, {}, None
    began = clock.now()
    handle = module.run(job, session)
    verdict, cause = thermal.follow(handle, session.phone, watch, clock, log, session.beat, began + left)
    entry = {"role": role, "began": began, "ended": clock.now(), "seconds": clock.now() - began,
             "peaks": dict(watch.peaks), "throttled": watch.throttled(), "valid": False,
             "start": watch.first, "end": watch.last,
             "verdict": verdict, "cause": cause}
    if verdict in STOPPED:
        return entry
    raw = handle.output()
    session.path.with_suffix(f".pass{index}.txt").write_text(raw)
    try:
        entry.update(table.measure(module.parse(raw, job), job["point"]))
    except BROKEN_OUTPUT as why:
        return dict(entry, verdict="unmeasured", backend=trial.fell_on(str(why)) or trial.UNCONFIRMED,
                    cause=f"output not understood: {why}")
    if verdict == "discarded":
        entry.update(valid=False, verdict=verdict, cause=cause)
    return entry


def one_series(record, campaign, session, module, job):
    """Wait, free memory, run the passes. Returns (status, cause) when the series must stop."""
    values, clock, phone = campaign.values, session.clock, session.phone
    series, rules = values["series"], dict(values["thermal"])
    watched = job["device"]["kind"] == "phone"
    if not watched:
        rules.update(required=[], stop={})
    watch, log = thermal.Watch(rules, clock, job["browser"]), record["sensors"].append
    plan = plans.Plan(series, record["identity"].get("fresh_install"))
    while plan.next():
        index = len(plan.done)
        if watched:
            held = thermal.wait(phone, watch, rules["pass" if index else "start"], clock, log)
            if held:
                return held
        if watched and not index:
            record["memory"] = thermal.free_memory(phone, job["device"], job["model"].get("need_bytes", 0))
            if record["memory"]["cause"]:
                return "refused", record["memory"]["cause"]
        entry = one_pass(module, job, session, watch, plan.next(), index, log, plan.left)
        record["passes"].append(entry)
        if entry["verdict"] in ENDS_SERIES:
            return entry["verdict"], entry["cause"]
        over = plan.after(entry["role"], entry["seconds"])  # its time is spent: judge what is left
        record["reduced"] = plan.reduced
        if over:
            return "abandoned", over
    return None


def attempt(mark, item, campaign, session, module, job, identity):
    """One session: written when it starts, and again whole when it ends."""
    series = campaign.values["series"]
    record = {"session": session.path.stem, "fingerprint": mark, "status": "started", "cause": "",
              "series": item, "identity": identity, "began": session.clock.stamp(),
              "settings": campaigns.reads(item, campaign), "reduced": False,
              "prompt": {name: job["prompt"][name] for name in prompts.KEPT},
              "passes": [], "sensors": []}
    table.store(session.path, record)
    try:
        ended = one_series(record, campaign, session, module, job)
    except engines.LinkLost as lost:
        ended = "interrupted", f"link lost: {lost}"
    wanted = series["reduced_measures" if record["reduced"] else "measures"]
    record.update(table.summarize(record["passes"], wanted, series))
    if ended is None:
        ended = ("complete" if record["median_rate"] is not None else "incomplete"), ""
    record["status"], record["cause"] = ended
    table.store(session.path, record)
    return record


def ready(item, campaign, module, session):
    """The job of a series and who runs it. Raises Unavailable before anything is launched."""
    values, phone = campaign.values, session.phone
    job = engines.job(item, values)
    job["prompt"] = prompts.for_point(values["prompt"], job["model"], job["point"])
    identity = dict(module.prepare(job, session), device_model=phone.model(),
                    prompt=job["prompt"]["sha256"], files=provenance.identity(job))
    if job["browser"]:
        identity["browser"] = phone.browser_version()
        if identity["browser"] == thermal.UNKNOWN:
            raise engines.Unavailable("the installed browser version is unreadable")
    return job, identity


def run(campaign, name, phone, clock, out, only=None, known=False):
    """Run every series of device `name` that has no complete session. Returns what was done,
    and with `known` the complete session of each series that was already done."""
    values, sessions = campaign.values, pathlib.Path(out) / "sessions"
    todo = [item for item in campaigns.series(campaign) if item["device"] == name
            and all(item[key] == value for key, value in (only or {}).items())]
    modules = {item["engine"]: engines.load(values["engines"][item["engine"]]["module"])
               for item in todo}
    made = []
    prompts.public_text.cache_clear()  # a campaign reads its public text again
    with leftovers.held(out, name, phone) as created:
        sessions.mkdir(exist_ok=True)
        for item in todo:
            for _ in range(values["series"]["attempts"]):
                created.clean(phone, name)
                session = engines.Session(phone, clock, created, sessions / "pending.json")
                try:
                    job, identity = ready(item, campaign, modules[item["engine"]], session)
                except (engines.Unavailable, engines.LinkLost) as why:
                    made.append({"series": item, "status": "refused", "cause": str(why)})
                    break
                mark = campaigns.fingerprint(item, campaign, {field: value for field, value
                                                              in identity.items() if field not in ONCE})
                past = [old for old in table.load(sessions)
                        if (old["fingerprint"], old["status"]) == (mark, "complete")]
                if past:
                    made += past[-1:] if known else []
                    break
                number = len(list(sessions.glob("*.json"))) + 1
                session.path = sessions / f"{number:04d}-{mark[:MARK_LENGTH]}.json"
                made.append(attempt(mark, item, campaign, session, modules[item["engine"]], job,
                                    identity))
                if made[-1]["status"] not in RETRIED:
                    break
    return made


def rehearse(out, overlay=REHEARSAL, sets=(), name="oneplus", clock=None, rest=None, only=None,
             known=False, **script):
    """A whole campaign on the scripted phone with simulated time. Returns (sessions, phone)."""
    campaign = campaigns.load(overlay, sets)
    clock = clock or factice.Clock()
    phone = factice.Scripted(clock, {**factice.at_rest(campaign, name), **(rest or {})}, **script)
    return run(campaign, name, phone, clock, out, only, known), phone


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--campaign", type=pathlib.Path, help="campaign file laid over the defaults")
    parser.add_argument("--set", action="append", default=[], metavar="name=value")
    parser.add_argument("--device", default="oneplus")
    parser.add_argument("--out", type=pathlib.Path, help="directory of the sessions, outside Git")
    parser.add_argument("--rehearse", action="store_true", help="scripted phone, simulated time")
    options = parser.parse_args(argv)
    try:
        campaign = campaigns.load(options.campaign, options.set)
        device = campaign.values["devices"][options.device]
    except (campaigns.Refused, KeyError) as refusal:
        print(f"campaign refused: {refusal}")
        return 2
    items = [item for item in campaigns.series(campaign) if item["device"] == options.device]
    print(json.dumps(table.forecast(campaign, items)))
    if not options.out:  # without a directory, only show what would run
        print("\n".join(json.dumps(item) for item in items))
        return 0
    try:
        if options.rehearse:
            made, _ = rehearse(options.out, options.campaign, options.set, options.device)
        else:
            clock = devices.Clock()
            phone = devices.connect(device, clock, thermal)
            made = run(campaign, options.device, phone, clock, options.out)
    except engines.Unavailable as why:
        print(f"not started: {why}")
        return 1
    for record in made:
        print(record["status"], json.dumps(record["series"]), record.get("median_rate"),
              "backend", trial.observed(record), record["cause"])
    lines = table.rows(table.load(options.out / "sessions"), control=campaign.values["control"])
    table.write(lines, options.out / "table.csv")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
