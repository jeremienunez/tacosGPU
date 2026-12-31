"""MNN through its own llm_bench. The tool fills the prompt with one repeated token, is
greedy, ignores the end of text, and prints its own rates: the decode wall speed is kept,
under its own definition. The first token is computed from the read rate, not timed.

Settings of the entry (options): backends ({backend: name for -a}), threads, precision,
dynamic_option, repeats, proofs ({backend: pattern}).
"""
import re

from . import Unreadable, native, threads

PROGRAM, MS = "llm_bench", 1000.0
DEFINITION = "MNN llm_bench: decode wall speed, sampling included, mean of its repetitions"
ROW = re.compile(r"\|\s*pp(\d+)\+tg(\d+)\s*\|\s*([\d.]+) ± [\d.]+<br>([\d.]+) ± [\d.]+\s*\|")
WALL = re.compile(r"decode wall speed \(incl\. sampling\): ([\d.]+) ± [\d.]+ tok/s")


def prepare(job, session):
    return native.identity(job, session)


def run(job, session):
    engine, model = native.placed(job, session)
    directory, program = native.beside(engine["files"][PROGRAM])
    point = job["point"]
    arguments = ["-m", model["files"]["config"], "-a", native.option(job, "backends")[job["backend"]],
                 "-t", threads.chosen(job), "-c", native.option(job, "precision"),
                 "-dyo", native.option(job, "dynamic_option"), "-p", 0, "-n", 0,
                 "-pg", f"{point['input']},{point['output']}", "-rep", native.option(job, "repeats")]
    return native.Pass(job, session, native.command(directory, program, arguments, job))


def parse(raw, job):
    row, wall = ROW.search(raw), WALL.search(raw)
    if not row or not wall:
        raise Unreadable("no result row and decode wall speed in the output")
    read_rate = float(row.group(3))
    if read_rate <= 0:
        raise Unreadable(f"read rate {read_rate} is not positive")
    return {"input_tokens": int(row.group(1)), "output_tokens": int(row.group(2)),
            "context": native.window(job, None), "reused": [],
            "own_rate": float(wall.group(1)), "rate_definition": DEFINITION,
            "first_token_ms": int(row.group(1)) / read_rate * MS, "first_token_computed": True,
            "backend": native.proved_backend(job, raw)}
