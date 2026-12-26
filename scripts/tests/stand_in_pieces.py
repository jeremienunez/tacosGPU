#!/usr/bin/env python3
"""Stands in for reference_pieces in the tests: no llama.cpp.

It reads texts as reference_pieces.py writes them and cuts each after every space and
at its end. An environment variable makes it misbehave in a chosen way: on its whole
answer, or on the last text that has several pieces, late in a record.

    reference_pieces < texts > ends
"""
import os
import struct
import sys

fault = os.environ.get("STAND_IN_PIECES_FAULT", "")
if len(sys.argv) != 1:
    sys.exit("stand-in: reference_pieces takes no argument")
if fault == "fails":
    sys.exit("stand-in: asked to fail")
data = sys.stdin.buffer.read()
answers, at = [], 0
while at < len(data):
    length, = struct.unpack_from("<I", data, at)
    text = data[at + 4:at + 4 + length]
    at += 4 + length
    ends, place = [], text.find(b" ")
    while place != -1:
        ends.append(place + 1)
        place = text.find(b" ", place + 1)
    if text and not text.endswith(b" "):
        ends.append(len(text))
    answers.append(ends)
several = max((which for which, ends in enumerate(answers) if len(ends) > 1), default=None)
if several is not None:
    ends = answers[several]
    answers[several] = {
        "other end": ends[:-2] + [ends[-2] - 1, ends[-1]],
        "an end past the text": ends[:-1] + [ends[-1] + 1],
        "an end short of the text": ends[:-1] + [ends[-1] - 1],
        "ends out of order": ends[:-2] + [ends[-1], ends[-2]],
        "an empty piece": ends[:-1] + [ends[-2], ends[-1]],
    }.get(fault, ends)
answers = {"one text less": answers[:-1], "one text more": answers + [[]]}.get(fault, answers)
out = b"".join(struct.pack(f"<{len(ends) + 1}I", len(ends), *ends) for ends in answers)
out = {"half a number": out[:-1], "one number less": out[:-4], "nothing": b""}.get(fault, out)
sys.stdout.buffer.write(out)
