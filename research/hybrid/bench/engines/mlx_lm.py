"""MLX through mlx_lm.benchmark, on this machine's CUDA backend. The tool fills the prompt
with random tokens, warms up by itself and prints its own rates for each trial: the last
trial is kept, under the tool's definition. The first token is computed, not timed.

Settings of the entry (options): trials, proofs. The provenance record may give the engine
an "environment": {name: path relative to the record}, set for the tool (its CUDA headers).
"""
import pathlib
import re
import shlex

from . import Unreadable, native

PROGRAM, MS = "python", 1000.0
SCRIPT = ("import mlx.core as mx; print('device', mx.default_device(), flush=True); "
          "from mlx_lm import benchmark; benchmark.main()")
DEFINITION = "mlx_lm.benchmark generation_tps, random prompt tokens, last trial"
ASKED = re.compile(r"Timing with prompt_tokens=(\d+), generation_tokens=(\d+)")
TRIAL = re.compile(r"^Trial \d+:\s+prompt_tps=([\d.]+), generation_tps=([\d.]+)", re.M)


def prepare(job, session):
    return native.identity(job, session)


def run(job, session):
    engine, model = native.placed(job, session)
    point, root = job["point"], pathlib.Path(job["provenance"]["record"]).parent
    variables = [f"{name}={shlex.quote(str(root / where))}"
                 for name, where in engine.get("environment", {}).items()]
    directory, _ = native.beside(model["files"]["weights"])
    words = [engine["files"][PROGRAM], "-c", SCRIPT, "--model", directory, "-p", point["input"],
             "-g", point["output"], "-n", native.option(job, "trials")]
    line = (f"cd {shlex.quote(native.work(job, session))} && exec env {' '.join(variables)} "
            + " ".join(shlex.quote(str(word)) for word in words))
    return native.Pass(job, session, line)


def parse(raw, job):
    asked, trials = ASKED.search(raw), TRIAL.findall(raw)
    if not asked or not trials:
        raise Unreadable("no trial in the output: " + " | ".join(raw.strip().splitlines()[-1:]))
    read_rate, rate = map(float, trials[-1])
    if read_rate <= 0:
        raise Unreadable(f"read rate {read_rate} is not positive")
    return {"input_tokens": int(asked.group(1)), "output_tokens": int(asked.group(2)),
            "context": native.window(job, None), "reused": [], "own_rate": rate,
            "rate_definition": DEFINITION, "first_token_ms": int(asked.group(1)) / read_rate * MS,
            "first_token_computed": True,
            "backend": native.proved_backend(job, raw)}
