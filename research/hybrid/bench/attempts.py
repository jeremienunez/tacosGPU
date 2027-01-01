"""One attempt of a series: what it needs, its passes, and the record of its session."""
import campaign as campaigns
import engines
import figures
import prompts
import table
import thermal
from engines import plan as plans
from engines import provenance, trial

STOPPED = ("interrupted", "abandoned")  # the engine was stopped: it left no output to read
ENDS_SERIES = (*STOPPED, "unmeasured")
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
        entry.update(figures.measure(module.parse(raw, job), job["point"]))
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
    record.update(figures.summarize(record["passes"], wanted, series))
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
