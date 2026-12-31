"""A scripted engine, clock and phone state: rehearse a campaign without a device.

The engine follows its campaign entry (engines.<name>.options): how long a pass
lasts, when tokens appear, and which fault to show. The tests use nothing else.
"""
import math

from . import LinkLost, Unreadable, provenance, threads, trial

END = "end"
MS = 1000.0
# Behaviour when the campaign entry says nothing. A list gives one value per pass.
DEFAULTS = {"pass_seconds": 2.0, "first_token_seconds": 0.5, "fault": "", "fault_pass": -1,
            "own_definition": "", "context": 0, "version": "factice", "fresh_install": False,
            "answer": "", "creates": [], "proves": ""}  # proves: a backend, or "asked"


class Clock:
    """Simulated time: sleeping costs nothing."""

    def __init__(self):
        self.time = 0.0

    def now(self):
        return self.time

    def sleep(self, seconds):
        self.time += seconds

    def stamp(self):
        return f"simulated second {self.time}"


def option(job, name, index=0):
    value = job["options"].get(name, DEFAULTS[name])
    if isinstance(value, list):
        return value[min(index, len(value) - 1)]
    return value


def encode(text):
    """The rehearsal vocabulary: one token per byte."""
    return list(text.encode())


def prepare(job, context):
    version = option(job, "version")
    if job["provenance"].get("record"):  # rehearse the provenance and the trial rules too
        version = provenance.label(*provenance.admitted(job), trial.note(job))
    return {"version": version, "fresh_install": option(job, "fresh_install"), **threads.told(job)}


class Handle:
    def __init__(self, job, context):
        self.job, self.clock, self.index = job, context.clock, context.pass_index
        self.end = self.clock.now() + option(job, "pass_seconds", self.index)
        self.stopped = False

    def done(self):
        return self.stopped or self.clock.now() >= self.end

    def stop(self):
        self.stopped = True

    def output(self):
        job, index, point = self.job, self.index, self.job["point"]
        fault = option(job, "fault")
        if option(job, "fault_pass") not in (-1, index):
            fault = ""
        if self.stopped or fault == "empty":
            return ""
        count = point["output"] - (fault == "wrong_output")
        first = option(job, "first_token_seconds") * MS
        last = option(job, "pass_seconds", index) * MS
        step = (last - first) / max(count - 1, 1)
        lines = [f"input {point['input'] + (fault == 'wrong_input')}",
                 f"context {option(job, 'context') or point['context']}",
                 f"answer {option(job, 'answer')}"]
        if fault in ("prompt_cache", "speculative"):
            lines.append(f"reused {fault}")
        shown = option(job, "proves", index)
        if shown:
            lines.append("backend " + (job["backend"] if shown == "asked" else shown))
        if fault == "error":
            lines.append("error generation failed")
        own = {"zero": 0.0, "negative": -1.0, "infinite": math.inf}.get(fault)
        if own is None and option(job, "own_definition"):
            own = count / (last / MS)  # counts the first token: not the bench's definition
        if own is not None:
            lines += [f"output {count}", f"rate {own}", f"first {first}",
                      f"definition {option(job, 'own_definition') or 'unspecified'}"]
        else:
            lines += [f"token {first + step * position}" for position in range(count)]
        text = "\n".join(lines + [END]) + "\n"
        return text[:len(text) // 2] if fault == "cut" else text


def run(job, context):
    for kind, value in job["options"].get("creates", DEFAULTS["creates"]):  # left on the device
        context.created.add(kind, value)
    return Handle(job, context)


def parse(raw, job):
    lines = raw.splitlines()
    if not lines or lines[-1] != END or not raw.endswith("\n"):
        raise Unreadable("output is empty or cut")
    fields, times, reused = {}, [], []
    for line in lines[:-1]:
        key, _, value = line.partition(" ")
        if key == "error":
            raise Unreadable("engine reported: " + value)
        if key == "token":
            times.append(float(value))
        elif key == "reused":
            reused.append(value)
        else:
            fields[key] = value
    result = {"input_tokens": int(fields["input"]), "context": int(fields["context"]),
              "reused": reused, "answer": fields["answer"],
              "backend": trial.proven(job, fields.get("backend"))}
    if times:
        return dict(result, output_tokens=len(times), token_ms=times)
    return dict(result, output_tokens=int(fields["output"]), own_rate=float(fields["rate"]),
                first_token_ms=float(fields["first"]), rate_definition=fields["definition"])


class Scripted:
    """A phone that follows a script: rehearses a campaign, and serves the tests.
    `events` are (start, end, changes); `apps` gives the bytes each one frees when closed."""

    LOCK = "scripted-"  # its lock is not the one of the device it stands for

    def __init__(self, clock, rest, events=(), apps=None, version="factice", stuck=()):
        self.clock, self.rest, self.events = clock, dict(rest), list(events)
        self.apps, self.version, self.stuck = dict(apps or {}), version, list(stuck)
        self.closed, self.removed, self.reads = [], [], 0

    def snapshot(self):
        now, state = self.clock.now(), dict(self.rest)
        self.reads += 1
        state["stamp"] = now
        state["available_bytes"] += sum(self.apps[name] for name in self.closed)
        for start, end, changes in self.events:
            if start <= now < end:
                state.update(changes)
        if state.get("link") is False:
            raise LinkLost("the scripted phone does not answer")
        return state

    def model(self):
        return self.rest.get("model", "")

    def browser_version(self):
        return self.version

    def background_apps(self):
        return [name for name in self.apps if name not in self.closed]

    def close(self, package):
        self.closed.append(package)

    def tunnels(self):
        return []

    def remove(self, kind, value):
        if value in self.stuck:
            raise RuntimeError(f"cannot remove {value}")
        self.removed.append([kind, value])


def at_rest(campaign, device, need_bytes=0):
    """A phone state where every start condition holds and no stop is reached."""
    thermal, state = campaign.values["thermal"], {}
    edge = {"below": lambda limit: math.nextafter(limit, -math.inf),
            "above": lambda limit: math.nextafter(limit, math.inf),
            "at_most": lambda limit: limit, "at_least": lambda limit: limit}
    for name, condition in thermal["stop"].items():  # just outside every stop
        how, limit = next(iter(condition.items()))
        state[name] = edge["above" if how in ("at_most", "below") else "below"](limit)
    for group in ("pass", "start"):  # then inside both; the start conditions come last
        for name, condition in thermal[group].items():
            how, limit = next(iter(condition.items()))
            state[name] = edge[how](limit)
    need = max((model.get("need_bytes", 0) for model in campaign.values["models"].values()),
               default=need_bytes)
    margin = campaign.values["devices"][device]["memory_margin_bytes"]
    state.update(available_bytes=need + margin, locked=False, plugged=True, foreground=True)
    return state
