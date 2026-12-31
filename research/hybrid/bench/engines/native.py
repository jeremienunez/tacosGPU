"""What native engines share: settings that must be given, proved files and their place
on the device, one guarded process per pass, and the backend that an output proves."""
import pathlib
import re
import shlex
import threading
import time

from . import LinkLost, Unavailable, Unreadable, provenance, threads, trial
from . import device as devices

HEARTBEAT, MARK, RAN = devices.OWN, ".proved", "ran-"
BEATS_PER_GUARD = 3
FIXED = "context fixed at {size} by the model file"
DYNAMIC = "no context window to set"
STATE = ('cd {directory} 2>/dev/null && for f in {names}; do '
         'echo "$(cat "$f{mark}" 2>/dev/null)|$(stat -c "%s %Y" "$f" 2>/dev/null)"; done; true')


def option(job, name):
    """A setting of the engine entry. Nothing is assumed: an absent one refuses the series."""
    try:
        return job["options"][name]
    except KeyError:
        raise Unavailable(f"engines.{job['series']['engine']}.options.{name} is not set") from None


def names(job):
    """The entries of the provenance record that a job uses: (engine, model)."""
    return job["options"].get("provenance", job["series"]["engine"]), job["series"]["model"]


def work(job, session):
    """The directory of the bench on the device."""
    return job["device"]["remote_dir"] or str(session.path.parent)


def layout(entry, name, root):
    """Where the files of one proved entry go on the phone: {label: (local, remote)}."""
    files = entry["files"]
    common = next(iter(files.values())).parent
    while not all(common in path.parents for path in files.values()):
        common = common.parent
    return {label: (path, f"{root}/{name}/{path.relative_to(common).as_posix()}")
            for label, path in files.items()}


def on_device(entry, name, job, session):
    """The same entry with the paths of the device. On the phone each file must carry the
    mark that engines.install wrote: its hash, its size and its date."""
    if job["device"]["kind"] != "phone":
        return dict(entry, files={label: str(path) for label, path in entry["files"].items()})
    plan = layout(entry, name, job["device"]["remote_dir"])
    directory = f"{job['device']['remote_dir']}/{name}"
    inside = {label: remote[len(directory) + 1:] for label, (_, remote) in plan.items()}
    answer = session.phone.shell(STATE.format(directory=shlex.quote(directory), mark=MARK,
                                              names=" ".join(map(shlex.quote, inside.values()))))
    states = dict(zip(plan, answer.splitlines()))
    for label, (local, _) in plan.items():
        mark, _, state = states.get(label, "|").partition("|")
        if not state or mark != f"{provenance.sha256(local)} {state}":
            raise Unavailable(f"{inside[label]}: not installed on the device, or changed "
                              "there since: run engines.install")
    return dict(entry, files={label: remote for label, (_, remote) in plan.items()})


def placed(job, session, proved=None):
    """Proved engine and model, each file at its path on the device."""
    return [on_device(entry, name, job, session)
            for entry, name in zip(proved or provenance.admitted(job), names(job))]


def ran(job, session):
    item = job["series"]
    return f"{work(job, session)}/{RAN}{item['engine']}-{item['backend']}-{item['model']}"


def identity(job, session):
    """What prepare returns for a native engine. The first run after an install is told,
    and every condition that this engine cannot hold is written on its line."""
    engine, model = proved = provenance.admitted(job)
    placed(job, session, proved)
    seen = session.phone.shell(f"ls {shlex.quote(ran(job, session))} 2>/dev/null || true")
    fixed = job["options"].get("fixed_context")
    notes = [FIXED.format(size=fixed) if fixed else "",
             DYNAMIC if job["options"].get("dynamic_context") else "",
             *job["options"].get("notes", []), trial.note(job)]
    version = provenance.label(engine, model, provenance.SEPARATOR.join(filter(None, notes)))
    return {"version": version, "fresh_install": not seen, **threads.told(job)}


def window(job, applied):
    """The context to report. An engine whose window cannot be set declares why, and its
    line carries it: options.fixed_context (the size held by the model file, which the
    output must show) or options.dynamic_context (memory grows with the tokens)."""
    fixed = job["options"].get("fixed_context")
    if fixed is not None and applied in (None, fixed):
        return job["point"]["context"]
    if fixed is not None:
        raise Unreadable(f"the engine applied context {applied}, its entry declares {fixed}")
    if applied is None and job["options"].get("dynamic_context"):
        return job["point"]["context"]
    return applied


def proved_backend(job, raw):
    """The backend that the output proves, by the patterns of engines.<name>.options.proofs.
    The asked one is looked for first; another one found alone is a fallback, refused."""
    proofs = option(job, "proofs")
    found = [name for name in (job["backend"], *proofs)
             if name in proofs and re.search(proofs[name], raw)]
    return trial.proven(job, found[0] if found else None)


def command(directory, program, arguments, job):
    """The shell line of one program in its directory, after the prefix of the entry."""
    words = [*job["options"].get("prefix", []), "./" + program, *map(str, arguments)]
    return (f"cd {shlex.quote(directory)} && exec env LD_LIBRARY_PATH=. "
            + " ".join(map(shlex.quote, words)))


def beside(path):
    """(directory, name) of a file on the device."""
    directory, _, name = str(path).rpartition("/")
    return directory, name


def guard(job, session):
    """The heartbeat of this session on the device; the bench refreshes it at each reading."""
    heartbeat = f"{work(job, session)}/{HEARTBEAT}-{session.path.stem}"
    if heartbeat not in session.kept:
        session.phone.shell(f"touch {shlex.quote(heartbeat)}")
        session.created.add("file", heartbeat)
        session.kept[heartbeat] = True
        session.beat = lambda: session.phone.shell(f"touch -c {shlex.quote(heartbeat)}")
    return heartbeat


def keep_alive(job, session):
    """Refresh the heartbeat between the passes too, for a program that outlives a pass.
    It ends with the session: once the heartbeat is removed, nothing brings it back."""
    heartbeat, period = guard(job, session), job["device"]["guard_seconds"] / BEATS_PER_GUARD

    def beat():
        while heartbeat in session.kept and ["file", heartbeat] in session.created.items:
            try:
                session.beat()
            except LinkLost:  # the guard on the device takes over
                return
            time.sleep(period)
    threading.Thread(target=beat, daemon=True).start()


def halt(job, session):
    """Stop what this session runs on the device: without its heartbeat the guard ends it.
    When the link is lost the guard does the same by itself."""
    heartbeat = guard(job, session)
    session.kept.clear()
    try:
        session.phone.shell(f"rm -f {shlex.quote(heartbeat)}")
    except LinkLost:
        pass


def own(job, session, path):
    """Declare a file written on the phone, so that the bench removes it afterwards."""
    if job["device"]["kind"] == "phone":
        session.created.add("file", path)
    return path


def start(job, session, line, output):
    """Launch `line` on the device under the guard, its output kept in a file there.
    The heartbeat is refreshed first: the wait before a pass may outlast the guard."""
    session.phone.shell(f"touch {shlex.quote(ran(job, session))}")
    line = f"{line} > {shlex.quote(own(job, session, output))} 2>&1"
    heartbeat = shlex.quote(guard(job, session))
    session.beat()
    return session.phone.start(devices.guarded(line, heartbeat, job["device"]["guard_seconds"]))


class Pass:
    """One process for one pass."""

    def __init__(self, job, session, line):
        self.job, self.session = job, session
        self.path = f"{work(job, session)}/{session.path.stem}-pass{session.pass_index}.out"
        self.child = start(job, session, line, self.path)

    def done(self):
        return self.child.poll() is not None

    def stop(self):
        halt(self.job, self.session)

    def output(self):
        return self.session.phone.read(self.path)
