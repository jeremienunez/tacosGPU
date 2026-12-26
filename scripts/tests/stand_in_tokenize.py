#!/usr/bin/env python3
"""Stands in for llama-tokenize in the tests: no llama.cpp and no model.

It wants the options that reference_tokens.py must give. The first token it prints is
the sum of the bytes of the file given as the model, which tells two files of one length
apart; then one token per byte of the text, each 1,000 higher when markers are read as
tokens. An environment variable makes it
misbehave in a chosen way, on every run or, for `other token`, on one kind of text.

    llama-tokenize -m <file> -f <text file> --ids --no-escape --log-disable [--no-parse-special]
"""
import os
import sys
from pathlib import Path

arguments = sys.argv[1:]
fault = os.environ.get("STAND_IN_TOKENIZE_FAULT", "")
plain = arguments[7:] == ["--no-parse-special"]
if len(arguments) < 7 or arguments[0] != "-m" or arguments[2] != "-f" \
        or arguments[4:7] != ["--ids", "--no-escape", "--log-disable"] or (arguments[7:] and not plain):
    sys.exit("stand-in: not the options of llama-tokenize: " + " ".join(arguments))
if fault == "fails":
    sys.exit("stand-in: asked to fail")
tokens = [sum(Path(arguments[1]).read_bytes())]
tokens += [byte + (0 if plain else 1000) for byte in Path(arguments[3]).read_bytes()]
if fault == "other token" and plain and Path(arguments[3]).read_bytes().endswith(b"\n"):
    tokens[-1] += 1  # only where a text ends with a line feed and markers are text: late in a record
printed = "[" + ", ".join(map(str, tokens)) + "]\n"
printed = {"log line": "some line of log\n" + printed, "no list": "Total number of tokens: 3\n",
           "no line end": printed[:-1], "two lists": printed + printed,
           "not ids": printed.replace("[", "[-", 1), "nothing": ""}.get(fault, printed)
sys.stdout.write(printed)
