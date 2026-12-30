"""ExecuTorch through its own llama_main. One process is one warm-up and one generation;
the tool prints its counts and its clock marks, from which the rate follows the bench's
definition: tokens after the first, over the time since the first.

Settings of the entry (options): threads, word (when set, the prompt is this word repeated
once per token asked; otherwise the public text of the point), arguments, proofs.
"""
import json
import re

from . import Unreadable, native

PROGRAM, MARK, MS = "llama_main", "PyTorchObserver ", 1000.0
DEFINITION = "tokens after the first / time since the first, on the tool's clock"
CONTEXT = re.compile(r"max_context_len (\d+)")


def prepare(job, session):
    return native.identity(job, session)


def run(job, session):
    engine, model = native.placed(job, session)
    directory, program = native.beside(engine["files"][PROGRAM])
    word, point = job["options"].get("word"), job["point"]
    prompt = word * point["input"] if word else job["prompt"]["text"]
    arguments = [f"--model_path={model['files']['weights']}",
                 f"--tokenizer_path={model['files']['tokenizer']}", f"--prompt={prompt}",
                 "--temperature=0", f"--max_new_tokens={point['output']}", "--ignore_eos", "--warmup",
                 f"--cpu_threads={native.option(job, 'threads')}", *native.option(job, "arguments")]
    return native.Pass(job, session, native.command(directory, program, arguments, job))


def parse(raw, job):
    marks = [line[line.index(MARK) + len(MARK):] for line in raw.splitlines() if MARK in line]
    if not marks:
        raise Unreadable("no line of figures in the output")
    figures, context = json.loads(marks[-1]), CONTEXT.findall(raw)
    unit = figures["SCALING_FACTOR_UNITS_PER_SECOND"]
    since_first = (figures["inference_end_ms"] - figures["first_token_ms"]) / unit
    if since_first <= 0:
        raise Unreadable("no time passed between the first and the last token")
    to_first = (figures["first_token_ms"] - figures["inference_start_ms"]) / unit
    return {"input_tokens": figures["prompt_tokens"], "output_tokens": figures["generated_tokens"] + 1,
            "context": native.window(job, int(context[-1]) if context else None), "reused": [],
            "own_rate": figures["generated_tokens"] / since_first,
            "rate_definition": DEFINITION, "first_token_ms": to_first * MS,
            "backend": native.proved_backend(job, raw)}
