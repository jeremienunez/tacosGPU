"""An engine that runs in the browser. The bench serves its page, the adapter of the engine,
the files of the engine and of the model from this machine, opens the page in the browser
of the device, and gives it its orders one pass at a time: the page times each token.

On the phone the page comes through an adb tunnel and opens in a tab, which the bench
closes itself. On the desk the browser is a process of its own, with a profile of its own,
under the guard. Nothing is installed on the device. The page keeps the model from one
pass to the next, and one page serves one series.

Settings of the entry (options): adapter (the module of the engine for the page) and beside
(the other files it imports), files of engines/ served under their own name; ready_seconds
and pass_seconds (how long the page may stay silent); arguments (of the desk browser);
devtools (the debugging socket of the phone browser); proofs ({backend: pattern}, read in
what the page says when it is ready; a page that says fallback=... did not hold the backend
asked, whatever it names); available_bytes (told to the page when the device
has no reading of its own). The adapter reads the others.
"""
import atexit
import json
import pathlib
import queue
import re
import shlex
import shutil
import tempfile
import threading

from . import LinkLost, Unavailable, Unreadable, local, native, provenance, tabs, trial

HERE = pathlib.Path(__file__).parent
PAGE, ADAPTER = ("page.html", "page.mjs"), "adapter.mjs"
PROFILE, LOG = "tacosgpu-bench-browser-", "browser.log"
FIRST = ["--no-first-run", "--no-default-browser-check"]
FAILED = (Unavailable, LinkLost, OSError, ValueError, KeyError)
FELL = re.compile(r"\bfallback=\w*")
STOPPED = {"event": "failed", "reason": "stopped by the bench"}
PAGES = []  # the pages still served by this process: one series at a time


def files(job, engine, model):
    """Everything the page may ask for, by the name it asks. Nothing else exists."""
    beside = [native.option(job, "beside"), native.option(job, "adapter")]
    own = {pathlib.Path(name).name: HERE / name for name in beside[0]}
    return {**{name: HERE.parent / name for name in PAGE}, **own, ADAPTER: HERE / beside[1],
            **engine["files"], **model["files"]}


def shut():
    """End every page of this process: its server, and the profile of its desk browser."""
    while PAGES:
        PAGES.pop().shut()


atexit.register(shut)


def prepare(job, session):
    """Nothing is launched here: the page opens at the first pass. A file of the page that
    is not on this machine is refused now, and the page of the series before is shut."""
    shut()
    engine, model = provenance.admitted(job)
    missing = sorted(str(path) for path in files(job, engine, model).values() if not pathlib.Path(path).is_file())
    if missing:
        raise Unavailable("not on this machine: " + ", ".join(missing))
    notes = [*job["options"].get("notes", []), trial.note(job)]
    version = provenance.label(engine, model, provenance.SEPARATOR.join(filter(None, notes)))
    return {"version": version, "fresh_install": False}


class Page:
    """The page of one series: its server, its place on the device, what it said when ready."""

    def __init__(self, job, session):
        self.job, self.session, self.profile, self.ready = job, session, None, None
        engine, model = provenance.admitted(job)
        self.sizes = {label: path.stat().st_size for label, path in model["files"].items()}
        self.served = local.Local(files(job, engine, model), job["server"]).__enter__()
        PAGES.append(self)

    def show(self):
        """Open the page in the browser of the device, and record what must be undone."""
        job, session, address = self.job, self.session, self.served.url + PAGE[0]
        if job["device"]["kind"] == "phone":
            port = f"tcp:{self.served.server.server_port}"
            session.phone.call("reverse", port, port)
            session.created.add("tunnel", port)
            session.created.add("tab", tabs.named(native.option(job, "devtools"), self.served.url))
            return tabs.show(session.phone, address)
        self.profile = tempfile.mkdtemp(prefix=PROFILE)
        words = [job["device"]["browser"], *native.option(job, "arguments"), *FIRST,
                 f"--user-data-dir={self.profile}", address]
        native.keep_alive(job, session)
        native.start(job, session, "exec " + " ".join(map(shlex.quote, words)),
                     f"{native.work(job, session)}/{session.path.stem}-{LOG}")

    def told(self):
        """What the page receives of a job: the point, the backend, the settings, the prompt,
        the sizes of the model files, and the memory that the device has free."""
        job = self.job
        free = self.session.phone.snapshot().get("available_bytes", job["options"].get("available_bytes"))
        return {"point": job["point"], "backend": job["backend"], "options": job["options"],
                "prompt": {name: job["prompt"][name] for name in ("text", "identifiers")},
                "bytes": self.sizes, "available_bytes": free}

    def ask(self, order, seconds):
        """Give one order and wait for what the page says. A failure or a silence is told."""
        self.served.orders.put(order)
        try:
            said = self.served.results.get(timeout=seconds)
        except queue.Empty:
            raise Unavailable(f"the page said nothing in {seconds} s") from None
        if said.get("event") == "failed":
            raise Unavailable(f"the page failed: {said.get('reason')}")
        return said

    def close(self):
        """End the computation at once: the tab is closed, or the desk browser loses its guard."""
        self.served.results.put(STOPPED)
        if self.job["device"]["kind"] != "phone":
            native.halt(self.job, self.session)
        for kind, value in list(self.session.created.items):
            if kind == "tab":
                self.session.phone.remove(kind, value)
        self.shut()

    def shut(self):
        self.served.__exit__()
        if self.profile:
            shutil.rmtree(self.profile, ignore_errors=True)


class Order:
    """One pass: the page is opened and prepared at the first one, then follows its order."""

    def __init__(self, job, session):
        self.job, self.session, self.result = job, session, {"error": "no answer"}
        self.thread = threading.Thread(target=self.work, daemon=True)
        self.thread.start()

    def work(self):
        job, session = self.job, self.session
        try:
            page = session.kept.get(ADAPTER)
            if page is None:
                page = Page(job, session)
                page.show()
                page.ready = page.ask({"do": "prepare", "job": page.told()}, native.option(job, "ready_seconds"))
                session.kept[ADAPTER] = page
            said = page.ask({"do": "pass", "pass": session.pass_index}, native.option(job, "pass_seconds"))
            self.result = {"ready": page.ready, "result": said}
        except FAILED as error:
            self.result = {"error": f"{type(error).__name__}: {error}"}

    def done(self):
        return not self.thread.is_alive()

    def stop(self):
        for page in list(PAGES):
            page.close()
        PAGES.clear()
        self.session.kept.pop(ADAPTER, None)

    def output(self):
        return json.dumps(self.result)


def run(job, session):
    return Order(job, session)


def parse(raw, job):
    data = json.loads(raw)
    if data.get("error") or not data.get("result"):
        raise Unreadable(data.get("error") or "the page gave no result")
    result, backend = data["result"], native.proved_backend(job, json.dumps(data["ready"]))
    fell = FELL.search(data["ready"]["version"])
    if fell:
        raise Unreadable(trial.TOLD.format(asked=job["backend"], said=fell[0]))
    return {"input_tokens": result["input_tokens"], "output_tokens": result["output_tokens"],
            "context": native.window(job, result["context"]), "reused": result["reused"],
            "token_ms": result["token_ms"],
            "answer": f"{result['answer_sha256']} {result['answer_length']}",
            "backend": backend}
