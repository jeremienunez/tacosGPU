"""llama.cpp through its own server. The prompt is given as token identifiers and each
produced token is timed when it reaches the bench; the server's own counts are checked.
One server per series, started at the first pass: the model is loaded once.

The server sends a token only once its text is whole: when a character is cut across
tokens, fewer events arrive than tokens were produced. The count is then the server's,
and so is the rate, under its own name; the first token keeps the time of the first event.

Settings of the entry (options): threads, layers ({backend: -ngl value}), port, arguments
(more server arguments), ready_seconds, poll_seconds, request_seconds, proofs
({backend: pattern}).
"""
import json
import re
import threading
import urllib.request

from . import LinkLost, Unavailable, Unreadable, native, refusal, threads

HOST, PROGRAM, LOG, LISTENING = "127.0.0.1", "llama-server", "llama-server.log", "listening on"
EVENT, MS, TAIL = b"data: ", 1000.0, -3
CONTEXT = re.compile(r"llama_context: n_ctx\s+= (\d+)")
OWN = "llama.cpp server: tokens produced / its own time from the end of the prompt"
FAILED = (Unavailable, LinkLost, OSError, ValueError, KeyError)


def prepare(job, session):
    return native.identity(job, session)


def server(job, session, stopped):
    """Address and log of the server of this series. Raises Unavailable if it never listens.
    A start that ends at once is tried again: the port of an earlier server may not be free yet.
    A server that says why the point does not fit is not: its own words are the reason."""
    if "server" in session.kept:
        return session.kept["server"]
    engine, model = native.placed(job, session)
    phone, clock, port = session.phone, session.clock, native.option(job, "port")
    directory, _ = native.beside(engine["files"][PROGRAM])
    log = f"{native.work(job, session)}/{session.path.stem}-{LOG}"
    arguments = ["-m", model["files"]["weights"], "-c", job["point"]["context"],
                 "-ngl", native.option(job, "layers")[job["backend"]],
                 "-t", threads.chosen(job), "--host", HOST, "--port", port,
                 *native.option(job, "arguments")]
    line = native.command(directory, PROGRAM, arguments, job)
    native.keep_alive(job, session)
    deadline, pause = clock.now() + native.option(job, "ready_seconds"), native.option(job, "poll_seconds")
    child = native.start(job, session, line, log)
    while LISTENING not in phone.read(log):
        if clock.now() > deadline or stopped.is_set():
            native.halt(job, session)
            raise Unavailable("the server never listened: " + " | ".join(phone.read(log).splitlines()[TAIL:]))
        clock.sleep(pause)
        if child.poll() is not None and LISTENING not in phone.read(log):
            told = refusal(job, phone.read(log))
            if told:
                native.halt(job, session)
                raise Unavailable(told)
            child = native.start(job, session, line, log)
    if job["device"]["kind"] == "phone":
        port = int(phone.call("forward", "tcp:0", f"tcp:{port}"))
        session.created.add("tunnel", f"forward tcp:{port}")
    session.kept["server"] = {"url": f"http://{HOST}:{port}", "log": phone.read(log)}
    return session.kept["server"]


def ask(found, job, clock, stopped):
    """One request, greedy, nothing reused. Returns the events with their arrival times."""
    body = {"prompt": job["prompt"]["identifiers"], "n_predict": job["point"]["output"],
            "temperature": 0, "cache_prompt": False, "ignore_eos": True, "stream": True,
            "return_tokens": True}
    request = urllib.request.Request(found["url"] + "/completion", json.dumps(body).encode(),
                                     {"Content-Type": "application/json"})
    events, final, sent = [], None, clock.now()
    with urllib.request.urlopen(request, timeout=native.option(job, "request_seconds")) as answer:
        for line in answer:
            if stopped.is_set():
                break
            if not line.startswith(EVENT):
                continue
            event = json.loads(line[len(EVENT):])
            if event.get("stop"):
                final = {name: event.get(name) for name in ("timings", "tokens_evaluated", "truncated")}
            elif event.get("tokens"):
                events.append({"ms": (clock.now() - sent) * MS, "tokens": event["tokens"]})
    return {"events": events, "final": final, "log": found["log"]}


class Request:
    """One pass: a request to the server of the series, followed without blocking the bench."""

    def __init__(self, job, session):
        self.job, self.session = job, session
        self.result, self.stopped = {"error": "no answer"}, threading.Event()
        self.thread = threading.Thread(target=self.work, args=(job, session), daemon=True)
        self.thread.start()

    def work(self, job, session):
        try:
            self.result = ask(server(job, session, self.stopped), job, session.clock, self.stopped)
        except FAILED as error:
            self.result = {"error": f"{type(error).__name__}: {error}"}

    def done(self):
        return not self.thread.is_alive()

    def stop(self):
        self.stopped.set()
        native.halt(self.job, self.session)  # the server stops computing at once

    def output(self):
        return json.dumps(self.result)


def run(job, session):
    return Request(job, session)


def parse(raw, job):
    data = json.loads(raw)
    if data.get("error") or not data.get("final"):
        raise Unreadable(data.get("error") or "the answer was cut before its end")
    timings, context = data["final"]["timings"], CONTEXT.search(data["log"])
    identifiers = [token for event in data["events"] for token in event["tokens"]]
    times = [event["ms"] for event in data["events"] for _ in event["tokens"]]
    reused = [f"{name} is {timings[name]}" for name in ("cache_n", "draft_n") if timings.get(name)]
    produced = timings["predicted_n"]
    if len(times) > produced:
        raise Unreadable(f"{len(times)} tokens were sent, the server counts {produced}")
    if len(times) == produced:
        timed = {"token_ms": times}
    else:  # tokens held back until their text was whole
        timed = {"own_rate": timings["predicted_per_second"], "rate_definition": OWN,
                 "first_token_ms": times[0] if times else None}
    return {"input_tokens": timings["prompt_n"], "output_tokens": produced, **timed,
            "context": native.window(job, int(context.group(1)) if context else None),
            "reused": reused, "answer": " ".join(map(str, identifiers)),
            "backend": native.proved_backend(job, data["log"])}
