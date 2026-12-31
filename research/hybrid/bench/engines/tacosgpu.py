"""Our engine through its command line, one process for each pass. The prompt is given as
token identifiers, and the engine reports each token when it produces it (--trace-ids): a
loop on the device stamps each of these lines as it arrives. A process reads the model
again at each pass, so the first token counts that load: the entry says so. The command
does not say how many identifiers it read: they are counted on the device, in its file.

Settings of the entry (options): threads (0: the engine chooses), arguments (more options
of the command), proofs ({backend: pattern}).
"""
import re
import shlex

from . import Unreadable, native, threads

PROGRAM, MS, START, SENT, FAILED = "tacosgpu", 1000.0, "start", "sent", "tacosgpu:"
NOW = '"${EPOCHREALTIME:-$(date +%s.%N)}"'  # the clock of the shell, else the program date
# The command becomes the process that the guard watches; the loop ends with its last line.
SCRIPT = ("rm -f {pipe}; mkfifo {pipe} || exit 1; echo {now} {start}; "
          "echo {now} {sent} $(wc -w < {prompt}); "
          '{{ while IFS= read -r line; do echo {now} "$line"; done < {pipe}; rm -f {pipe}; }} & '
          "exec {words} < {prompt} > /dev/null 2> {pipe}")
LINE = re.compile(r"^(\d+(?:\.\d+)?) (.*)$", re.MULTILINE)
TOKEN, STOP = re.compile(r"token (\d+)"), re.compile(r"stop (\w+)")
CONTEXT = re.compile(r"setting context \w+ (\d+)")
FEWER = re.compile(r"setting threads started (\d+)")
COUNT = re.compile(rf"^\S+ {SENT} (\d+)$", re.MULTILINE)


def prepare(job, session):
    return native.identity(job, session)


def sent(job, session):
    """The file of the identifiers on the device, written once for a series."""
    if "prompt" not in session.kept:
        local = session.path.with_name(f"{session.path.stem}-prompt.txt")
        local.write_text(" ".join(map(str, job["prompt"]["identifiers"])))
        remote = f"{native.work(job, session)}/{local.name}"
        if job["device"]["kind"] == "phone":
            session.phone.push(local, native.own(job, session, remote))
        session.kept["prompt"] = remote
    return session.kept["prompt"]


def run(job, session):
    engine, model = native.placed(job, session)
    directory, program = native.beside(engine["files"][PROGRAM])
    point, prompt = job["point"], sent(job, session)
    count = ["--threads", threads.chosen(job)] if job["options"].get("threads") else []
    words = [*job["options"].get("prefix", []), "./" + program, "--model", model["files"]["weights"],
             "--context", point["context"], "--max-new-tokens", point["output"], "--prompt-ids",
             "--trace-ids", "--trace-settings", *count, *native.option(job, "arguments")]
    pipe = native.own(job, session, f"{native.work(job, session)}/{session.path.stem}-trace.pipe")
    script = SCRIPT.format(pipe=shlex.quote(pipe), now=NOW, start=START, sent=SENT,
                           prompt=shlex.quote(prompt),
                           words=" ".join(shlex.quote(str(word)) for word in words))
    return native.Pass(job, session, f"cd {shlex.quote(directory)} && exec sh -c {shlex.quote(script)}")


def parse(raw, job):
    lines = [(float(stamp), text) for stamp, text in LINE.findall(raw)]
    began, count = [stamp for stamp, text in lines if text == START], COUNT.search(raw)
    said = [text for _, text in lines if text.split()[:1] not in ([START], [SENT])]
    if not began or not said or not STOP.fullmatch(said[-1]):
        why = next((text for text in said if text.startswith(FAILED)), said[0] if said else "no line")
        raise Unreadable(f"the command ended without its stop line: {why}")
    if not count:
        raise Unreadable("the output does not say how many identifiers the command received")
    fewer = FEWER.search(raw)
    if fewer:
        raise Unreadable(f"only {fewer.group(1)} threads started")
    tokens = [(stamp, TOKEN.fullmatch(text).group(1)) for stamp, text in lines if TOKEN.fullmatch(text)]
    context = CONTEXT.search(raw)
    return {"input_tokens": int(count.group(1)), "output_tokens": len(tokens),
            "context": native.window(job, int(context.group(1)) if context else None),
            "reused": [], "token_ms": [(stamp - began[0]) * MS for stamp, _ in tokens],
            "answer": " ".join(token for _, token in tokens),
            "backend": native.proved_backend(job, raw)}
