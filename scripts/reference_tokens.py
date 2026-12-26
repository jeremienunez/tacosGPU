#!/usr/bin/env python3
"""Write, or check, the tokens that the reference runtime gives for fixed texts.

The reference runtime is llama.cpp at the pinned revision, and its program
llama-tokenize cuts each text twice: with control markers read as tokens (`special`),
and with control markers read as ordinary text (`plain`). This script computes no
token: it gives the texts to the program and keeps what it prints.

    reference_tokens.py <llama-tokenize> --vocabulary <small_vocabulary.tsv>
                        --texts <texts.json> (--write | --check) <tokens.tsv>
    reference_tokens.py <llama-tokenize> --model <file.gguf> --texts <texts.json>
                        [--prompts <prompts.json> --outputs <reference_outputs.tsv>]
                        (--write | --check) <tokens.tsv>

With --vocabulary, the file given to the program is built from the record of a small
vocabulary, and each text is cut a third time with no marker read at all (`text`): the
program is then given the same vocabulary with its user-defined markers written as
control markers, and told to read the control markers as ordinary text. With --prompts,
the prompts of the reference run are cut before the texts, and the tokens of each must
be those that --outputs holds for it.
Needs Python 3.9 and nothing else. See docs/TOKENIZER.md.
"""
import argparse
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path

import vocabulary_file
from reference_record import fnv1a64, listed, read_lines, settle, stop

SCRIPT = "reference_tokens.py"
HEADER = [
    "# The tokens that llama.cpp, at the pinned revision, gives for fixed texts.",
    "# Written by scripts/reference_tokens.py: do not edit by hand.",
    "# Lines and fields are described in the README.md of this folder.",
]
# What the program prints with --ids: one line, the token ids between brackets.
PRINTED = re.compile(r"\[(?:\d+(?:, \d+)*)?\]\n")
# Longer than any run on the pinned file, which takes under a second.
SECONDS = 120
# The option that each way to read a text gives to the program.
WAYS = {"special": [], "plain": ["--no-parse-special"], "text": ["--no-parse-special"]}


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def cut(program, model, text, way, work):
    """The token ids that one run of the program gives for a text."""
    (work / "text").write_bytes(text)
    command = [program, "-m", model, "-f", work / "text", "--ids", "--no-escape", "--log-disable"]
    try:
        done = subprocess.run([str(part) for part in command + WAYS[way]], capture_output=True,
                              timeout=SECONDS, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        stop(SCRIPT, f"the program did not run to its end: {error}")
    require(done.returncode == 0, f"the program failed with code {done.returncode}:\n"
            f"{done.stderr[-2000:].decode('utf-8', 'replace')}")
    printed = done.stdout.decode("utf-8", "replace")
    require(PRINTED.fullmatch(printed) is not None,
            f"the program printed something else than token ids: {printed[:200]!r}")
    return json.loads(printed)


def without_markers(record):
    """The record of a vocabulary with each user-defined marker written as a control
    marker: told to read no control marker, the program then reads no marker at all."""
    return [re.sub(r"^(token\t\d+\t)user\t", r"\1control\t", line) for line in record]


def lines_of(program, models, entries, work):
    """A line for each text and each way to read it: its name, how markers were read,
    its bytes, its tokens. `models` gives, for each way, the file that the program reads."""
    lines = []
    for entry in entries:
        try:
            text = entry["text"].encode("utf-8")
        except UnicodeEncodeError:
            stop(SCRIPT, f"{entry['name']}: the text is not made of whole characters")
        for way, model in models.items():
            tokens = cut(program, model, text, way, work)
            lines.append("\t".join(["tokens", entry["name"], way, text.hex() or "-", str(len(tokens)),
                                    " ".join(map(str, tokens)) or "-"]))
    return lines


def held_by_outputs(prompts, lines, outputs):
    """Stop unless each prompt has, in the outputs of the reference run, the tokens found
    here for the way it reads markers. The outputs were written by another program."""
    recorded = {fields[1]: fields[2:] for fields in (line.split("\t") for line in outputs)
                if fields[0] == "tokens"}
    found = {tuple(fields[1:3]): fields[4:] for fields in (line.split("\t") for line in lines)}
    for prompt in prompts:
        mode = "special" if prompt.get("special") is True else "plain"
        require(isinstance(prompt.get("special"), bool), f"{prompt['name']}: no `special`")
        require(prompt["name"] in recorded, f"{prompt['name']}: no tokens in the outputs of the reference run")
        kept = recorded[prompt["name"]]
        require(kept == [mode] + found[(prompt["name"], mode)],
                f"{prompt['name']}: the reference run holds {kept}, "
                f"the program gives {found[(prompt['name'], mode)]} as {mode}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--vocabulary", type=Path)
    source.add_argument("--model", type=Path)
    parser.add_argument("--texts", type=Path, required=True)
    parser.add_argument("--prompts", type=Path)
    parser.add_argument("--outputs", type=Path)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    require((arguments.prompts is None) == (arguments.outputs is None),
            "give --prompts and --outputs together")
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    prompts = listed(SCRIPT, arguments.prompts, "prompts") if arguments.prompts else []
    entries = prompts + listed(SCRIPT, arguments.texts, "texts")
    names = [entry["name"] for entry in entries]
    twice = sorted({name for name in names if names.count(name) > 1})
    require(not twice, f"several texts have the same name: {', '.join(twice)}")
    require(arguments.program.is_file(), f"{arguments.program}: no such program")
    with tempfile.TemporaryDirectory() as temporary:
        work = Path(temporary)
        if arguments.vocabulary:
            record = read_lines(SCRIPT, arguments.vocabulary)
            built = vocabulary_file.build(record)
            model, plain = work / "vocabulary.gguf", work / "no_marker.gguf"
            model.write_bytes(built)
            plain.write_bytes(vocabulary_file.build(without_markers(record)))
            models = {"special": model, "plain": model, "text": plain}
            first = f"vocabulary\t{arguments.vocabulary.name}\tbytes={len(built)}\tfnv:{fnv1a64(built):016x}"
        else:
            model = arguments.model
            require(model.is_file(), f"{model}: no such file")
            digest = hashlib.sha256()
            with model.open("rb") as stream:
                for piece in iter(lambda: stream.read(1 << 20), b""):
                    digest.update(piece)
            models = {"special": model, "plain": model}
            first = f"model\t{model.name}\t{model.stat().st_size}\t{digest.hexdigest()}"
        lines = lines_of(arguments.program, models, entries, work)
    if prompts:
        held_by_outputs(prompts, lines, read_lines(SCRIPT, arguments.outputs))
    fresh = [first, f"count\ttexts\t{len(entries)}"] + lines
    settle(SCRIPT, "Reference tokens", HEADER, fresh, arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
