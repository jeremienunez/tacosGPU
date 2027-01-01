"""One attempt of a series: what it needs, its passes, and the record of its session."""
import campaign as campaigns
import engines
import figures
import points
import prompts
import table
import thermal
from engines import gguf, kv_format, provenance, trial
from engines import plan as plans

STOPPED = ("interrupted", "abandoned")  # the engine was stopped: it left no output to read
ENDS_SERIES = (*STOPPED, "unmeasured", "refused")
BROKEN_OUTPUT = (engines.Unreadable, KeyError, ValueError, IndexError)
# Settings of an engine that say that it does not set its context: a point of load refuses it.
UNSET = {"fixed_context": "its model file fixes it at {}", "dynamic_context": "it has no window to set"}
NOT_SET = "{point} asks a context, and this engine does not set its own: {why}"
NOT_DECLARED = ("{point} takes the context that the model file declares, and this file declares "
                "no context that is read here")
TOO_SMALL = "{point} asks {output} tokens of answer, the model file declares a context of {context}"
OWN_WORDS = "the engine refuses the point: "
BITS = 8  # in a byte


def sized(job):
    """The sizes of the point of this job. A point of load is refused to an engine that does
    not set its context; the whole context is the one of the model file, and nothing smaller
    stands for it."""
    name, point = job["series"]["point"], job["point"]
    if points.heavy(point):
        for setting, why in UNSET.items():
            if job["options"].get(setting):
                raise engines.Unavailable(NOT_SET.format(point=name, why=why.format(job["options"][setting])))
    if not point.get("whole_context"):
        return {size: point[size] for size in points.SIZES}
    said, output = gguf.of(job), point["output"]
    if said is None:
        raise engines.Unavailable(NOT_DECLARED.format(point=name))
    if said["context"] <= output:
        raise engines.Unavailable(TOO_SMALL.format(point=name, output=output, context=said["context"]))
    return {"input": said["context"] - output, "output": output, "context": said["context"]}


def needed(job):
    """The bytes that the model and the cache of the point take at the least. The cache counts
    when the model file says its shape and the entry of the engine says its format."""
    said, held = gguf.of(job), job["point"]["input"] + job["point"]["output"]
    cache = held * said["cache_values"] * job["kv_bits"] // BITS if said and job["kv_bits"] else 0
    return job["model"].get("need_bytes", 0) + cache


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
        entry.update(figures.measure(module.parse(raw, job), job["point"]), kv=kv_format.proved(job, raw))
    except BROKEN_OUTPUT as why:
        told = engines.refusal(job, raw)
        if told:
            return dict(entry, verdict="refused", cause=OWN_WORDS + told)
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
            record["memory"] = thermal.free_memory(phone, job["device"], needed(job))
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


def opened(mark, item, campaign, session, launch):
    """The record of a session before anything is known of it."""
    return {"session": session.path.stem, "fingerprint": mark, **launch, "status": "started", "cause": "",
            "series": item, "point": None, "identity": {}, "began": session.clock.stamp(),
            "settings": campaigns.reads(item, campaign), "reduced": False,
            "prompt": dict.fromkeys(prompts.KEPT), "passes": [], "sensors": []}


def refused(mark, item, campaign, session, launch, cause):
    """A series refused before any launch has its line too: nothing ran, and it says why."""
    record = opened(mark, item, campaign, session, launch)
    record.update(figures.summarize([], 1, campaign.values["series"]), status="refused", cause=cause)
    table.store(session.path, record)
    return record


def attempt(mark, item, campaign, session, launch, module, job, identity):
    """One session: written when it starts, and again whole when it ends."""
    series = campaign.values["series"]
    record = opened(mark, item, campaign, session, launch)
    record.update(identity=identity, point=job["point"],
                  prompt={name: job["prompt"][name] for name in prompts.KEPT})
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
    job["point"] = sized(job)
    job["prompt"] = prompts.for_point(values["prompt"], job["model"], job["point"])
    identity = dict(module.prepare(job, session), device_model=phone.model(),
                    prompt=job["prompt"]["sha256"], files=provenance.identity(job))
    if job["browser"]:
        identity["browser"] = phone.browser_version()
        if identity["browser"] == thermal.UNKNOWN:
            raise engines.Unavailable("the installed browser version is unreadable")
    return job, identity
