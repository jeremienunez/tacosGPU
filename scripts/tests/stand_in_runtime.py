#!/usr/bin/env python3
"""Stands in for the reference runtime in the tests: no model, no llama.cpp.

Called under the name of the program it replaces. A prompt is cut into its
bytes, and the logits after a token are computed from the tokens so far,
over a vocabulary of 25,000, with one clear winner. An environment variable
makes one of the programs misbehave in a chosen way.

    reference_run <model> <prompt file> <plain|special> <prefix> [<new tokens> <threads>]
    llama-tokenize ... -f <prompt file> [--no-parse-special] ...
    llama-debug ... -f <prompt file> --logits-output-dir <folder> [-fa off] ...
"""
import array
import os
import sys
import zlib
from pathlib import Path

VOCABULARY = 25000
name, arguments = Path(sys.argv[0]).name, sys.argv[1:]
fault = os.environ.get("STAND_IN_FAULT", "")
upstream_fault = os.environ.get("STAND_IN_UPSTREAM_FAULT", "")


def cut(prompt_file, special):
    return [byte + (1000 if special else 0) for byte in Path(prompt_file).read_bytes()]


def row_after(sequence):
    """Logits that depend on every token so far."""
    seed = zlib.crc32(" ".join(map(str, sequence)).encode())
    row = array.array("f", (((seed + 1) * (token + 1) * 2654435761 % 2**32) / 2**32 * 10 - 5
                            for token in range(VOCABULARY)))
    row[seed % VOCABULARY] = 9.0
    return row


def after(option):
    return arguments[arguments.index(option) + 1]


if name == "llama-tokenize":
    tokens = cut(after("-f"), "--no-parse-special" not in arguments)
    if upstream_fault == "other tokens":
        tokens[-1] += 1
    print("some line of log\n" + str(tokens))
elif name == "llama-debug":
    row = row_after(cut(after("-f"), False))
    if "-fa" not in arguments:  # the default settings give slightly different logits
        row = array.array("f", (value + 0.125 for value in row))
    elif upstream_fault == "other logits":
        row[3] += 0.5
    folder = Path(after("--logits-output-dir"))
    folder.mkdir()
    (folder / "llamacpp-model.bin").write_bytes(row.tobytes())
    (folder / "llamacpp-model-tokens.bin").write_bytes(b"not read")
else:
    if fault == "crash":
        sys.exit("stand-in: asked to fail")
    prompt_file, mode, prefix = arguments[1:4]
    tokens = cut(prompt_file, mode == "special")
    if fault == "other tokens":
        tokens[0] += 1

    def faulty_row(sequence):
        row = row_after(sequence)
        if fault == "close race":
            row[(row.index(9.0) + 1) % VOCABULARY] = 8.95
        if fault.startswith("shift "):  # every logit moves the same way: so does the mean
            row = array.array("f", (value + float(fault.split()[1]) for value in row))
        if fault.startswith("tilt "):  # one logit up, the next down: the mean stays
            row = array.array("f", (value + float(fault.split()[1]) * (1 - 2 * (token % 2))
                                    for token, value in enumerate(row)))
        if fault == "spike" and len(sequence) == 1:
            row[7] = 30.0  # only after the first token of a prompt, which chooses nothing
        return row

    added, stopped = [], "limit"
    if len(arguments) == 6:
        rows = [faulty_row(tokens[:count + 1]) for count in range(len(tokens))]
        while len(added) < int(arguments[4]):
            choice = max(range(VOCABULARY), key=lambda token: (rows[-1][token], -token))
            if fault in ("ends early", "wrong end") and added:
                stopped = "end token %d" % (choice + (fault == "wrong end"))
                break
            added.append(choice)
            rows.append(faulty_row(tokens + added))
        if fault.startswith("non-finite "):  # "non-finite -inf last": one such value in one row
            value, where = fault.split()[1:]
            rows[{"first": 0, "middle": len(rows) // 2, "last": -1}[where]][3] = float(value)
        with open(prefix + ".logits", "wb") as logits:
            for row in rows[:-1] if fault == "short" else rows:
                row.tofile(logits)
    with open(prefix + ".txt", "w") as report:
        report.write("vocabulary\t%d\nprompt\t%s\nadded\t%s\nstopped\t%s\nsystem\tstand-in\n"
                     % (VOCABULARY, " ".join(map(str, tokens)), " ".join(map(str, added)), stopped))
