#!/usr/bin/env python3
"""Write, or check, what the reference runtime computes on the fixed prompts.

The reference runtime is llama.cpp at the pinned revision, driven by the small
program built from reference/. For every prompt of
fixtures/bonsai-1.7b/prompts.json this script records the token ids. For the
prompts that are evaluated it also records the greedy continuation and, after
every token, a summary of the logits. See docs/REFERENCE.md.

    reference_outputs.py <reference_run program> <model.gguf> --write <file.tsv>
    reference_outputs.py <reference_run program> <model.gguf> --check <file.tsv> [--exact]

Both options may be given: the fresh file is written, then compared.
--check accepts the differences of another processor architecture, within the
tolerances of reference_rows.py; the token ids must be the same. --exact wants
the same lines, which holds on the architecture that wrote the file.
Needs Python 3.9 and nothing else.
"""
import argparse
import array
import hashlib
import json
import math
import platform
import subprocess
import sys
import tempfile
from pathlib import Path

import reference_rows
from reference_compare import RowDifferences, check, of_kind, require

PROMPTS = Path(__file__).resolve().parents[1] / "fixtures" / "bonsai-1.7b" / "prompts.json"
HEADER = [
    "# What llama.cpp, at the pinned revision, computes on prompts.json.",
    "# Written by scripts/reference_outputs.py: do not edit by hand.",
    "# Lines and fields are described in fixtures/bonsai-1.7b/README.md.",
]


def tabbed(*fields):
    return "\t".join(str(field) for field in fields)


def spaced(tokens):
    return " ".join(str(token) for token in tokens)


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for piece in iter(lambda: stream.read(1 << 20), b""):
            digest.update(piece)
    return digest.hexdigest()


def run_program(arguments, prompt, work):
    """One run of the reference program; what it wrote, as a dictionary."""
    require(not work.exists(), f"{work} is already there: give --keep a new directory")
    work.mkdir(parents=True)
    (work / "prompt.txt").write_bytes(prompt["text"].encode("utf-8"))
    mode = "special" if prompt["special"] else "plain"
    command = [arguments.program, arguments.model, work / "prompt.txt", mode, work / "out"]
    if "new_tokens" in prompt:
        command += [prompt["new_tokens"], arguments.threads]
    done = subprocess.run([str(part) for part in command], capture_output=True, text=True)
    require(done.returncode == 0,
            f"{prompt['name']}: the reference program failed:\n{done.stderr[-2000:]}")
    report = dict(line.split("\t", 1) for line in
                  (work / "out.txt").read_text(encoding="utf-8").splitlines())
    return {"mode": mode, "stopped": report["stopped"], "system": report["system"],
            "vocabulary": int(report["vocabulary"]), "logits": work / "out.logits",
            "tokens": [int(token) for token in report["prompt"].split()],
            "added": [int(token) for token in report["added"].split()]}


def rows(run):
    """Position, token at that position and row of logits, for every token of a run."""
    with run["logits"].open("rb") as stream:
        for position, token in enumerate(run["tokens"] + run["added"]):
            row = array.array("f")
            try:
                row.fromfile(stream, run["vocabulary"])
            except EOFError:
                sys.exit(f"reference_outputs.py: no logits for position {position}")
            yield position, token, row
        require(not stream.read(1), "more rows of logits than tokens")


def evaluated_lines(name, run, differences):
    """The lines of one evaluated prompt; each row is also given to differences."""
    sequence = run["tokens"] + run["added"]
    # What the runtime chose after the prompt: each added token, then the end token if any.
    choices = run["added"] + [int(word) for word in run["stopped"].split()[2:]]
    lines = [tabbed("added", name, run["stopped"], len(run["added"]), spaced(run["added"]))]
    for position, token, row in rows(run):
        # NaN and infinities are refused first: no summary of such a row is ever written.
        require(all(map(math.isfinite, row)), f"{name}, position {position}: non-finite logits")
        fields = reference_rows.summary(row)
        lines.append(tabbed("row", name, position, token, *fields))
        made = position - (len(run["tokens"]) - 1)
        if 0 <= made < len(choices):
            chosen = reference_rows.highest(row, 1)[0]
            require(chosen == choices[made], f"{name}, position {position}: the program "
                    f"chose token {choices[made]}, the row says {chosen}")
            require(reference_rows.lead(fields) >= reference_rows.MARGIN,
                    f"{name}, position {position}: the greedy choice leads by "
                    f"{reference_rows.lead(fields):.4g} only, under {reference_rows.MARGIN}: "
                    "another processor could choose otherwise. Change the prompt or shorten it.")
        differences.add(name, position, row, fields)
    return lines + [tabbed("digest", name, len(sequence), sha256(run["logits"]))]


def outputs(arguments, differences):
    """Every line for the current prompts; each row is also given to differences."""
    prompts = json.loads(arguments.prompts.read_text(encoding="utf-8"))["prompts"]
    require(prompts, "no prompt")
    model = Path(arguments.model)
    lines, system = [], set()
    with tempfile.TemporaryDirectory() as temporary:
        work = Path(arguments.keep or temporary)
        for prompt in prompts:
            run = run_program(arguments, prompt, work / prompt["name"])
            system.add(run["system"])
            lines.append(tabbed("tokens", prompt["name"], run["mode"], len(run["tokens"]),
                                spaced(run["tokens"])))
            if "new_tokens" in prompt:
                lines += evaluated_lines(prompt["name"], run, differences)
    require(len(system) == 1, f"the runs disagree on the runtime: {sorted(system)}")
    first = [tabbed("model", model.name, model.stat().st_size, sha256(model), run["vocabulary"]),
             tabbed("runtime", platform.machine(), system.pop())]
    return first + lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    parser.add_argument("model", type=Path)
    parser.add_argument("--write", type=Path)
    parser.add_argument("--check", type=Path)
    parser.add_argument("--exact", action="store_true")
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--keep", type=Path, help="new directory that keeps the full logits")
    parser.add_argument("--prompts", type=Path, default=PROMPTS)
    arguments = parser.parse_args()
    require(arguments.write or arguments.check, "give --write, --check, or both")
    require(sys.byteorder == "little" and array.array("f").itemsize == 4,
            "this script reads little-endian 32-bit floats")
    committed = [] if not arguments.check else [
        line for line in arguments.check.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")]
    differences = RowDifferences([] if arguments.exact else committed)
    fresh = outputs(arguments, differences)
    if arguments.write:
        arguments.write.write_text("\n".join(HEADER + fresh) + "\n", encoding="utf-8")
        print(f"Reference outputs written: {len(fresh)} lines, "
              f"{len(of_kind(fresh, 'row'))} rows of logits.")
    if arguments.check:
        check(committed, fresh, differences, arguments.exact)


if __name__ == "__main__":
    main()
