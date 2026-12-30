"""LiteRT-LM through litert_lm.cpp, the small program of this directory linked to the
library of the release. The library reads and produces exactly the tokens asked (its
benchmark mode: the content of the prompt is its own) and gives its own rates; the first
piece of the answer is timed by the program when it reaches the caller.

Settings of the entry (options): threads (0: the library decides), passes (sessions in one
process; the last one is the measure), proofs ({backend: pattern}).
"""
import re

from . import Unreadable, native

PROGRAM, MS = "litert_lm", 1000.0
END = re.compile(r"^end$", re.M)  # the library still logs after the last line of the program
DEFINITION = "LiteRT-LM benchmark: tokens produced / decode time, first token included"
READ = re.compile(r"^read (\d+) tokens at ([\d.]+) per second$", re.M)
PRODUCED = re.compile(r"^produced (\d+) tokens at ([\d.]+) per second$", re.M)
PIECE = re.compile(r"^piece ([\d.]+)$", re.M)
CONTEXT = re.compile(r"^context (\d+)$", re.M)
ERROR = re.compile(r"^error (.+)$", re.M)


def prepare(job, session):
    return native.identity(job, session)


def run(job, session):
    engine, model = native.placed(job, session)
    directory, program = native.beside(engine["files"][PROGRAM])
    point = job["point"]
    arguments = [model["files"]["weights"], job["backend"], point["input"], point["output"],
                 point["context"], native.option(job, "threads"), native.option(job, "passes")]
    return native.Pass(job, session, native.command(directory, program, arguments, job))


def parse(raw, job):
    failed = ERROR.search(raw)
    if failed or not END.search(raw):
        raise Unreadable(failed.group(1) if failed else "the output is empty or cut")
    last = raw[raw.rindex("\npass "):]  # the earlier passes warmed the engine up
    read, produced, context = READ.findall(last), PRODUCED.findall(last), CONTEXT.search(last)
    pieces = PIECE.findall(last)
    if len(read) != 1 or len(produced) != 1 or not pieces or not context:
        raise Unreadable("the last pass does not hold one read, one decode and its context")
    return {"input_tokens": int(read[0][0]), "output_tokens": int(produced[0][0]),
            "context": native.window(job, int(context.group(1))), "reused": [],
            "own_rate": float(produced[0][1]), "rate_definition": DEFINITION,
            "first_token_ms": float(pieces[0]), "backend": native.proved_backend(job, raw)}
