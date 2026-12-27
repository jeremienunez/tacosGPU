#!/usr/bin/env python3
"""Check S01 against the independent arithmetic of model_session, without Rust.

Each input includes the tokens emitted after its prompt, except EOS. Validate
each continuation against the previous scores before accepting any record.
"""
import argparse
import struct
from pathlib import Path

import model_session

# Name, prompt, emitted IDs. One more decision for B must be EOS.
CASES = (("a", (4, 0, 2), (0, 4, 4)), ("b", (1,), (2, 3)))
EOS = 1
QUOTA = 3
FILE = Path(__file__).resolve().parents[1] / "fixtures/session/greedy.tsv"


def record():
    inputs = tuple((name, prompt + emitted) for name, prompt, emitted in CASES)
    rows, _ = model_session.lines(inputs)
    out = ["# session, zero-based decision, winning ID, five F32 score words (hex)"]
    for name, prompt, emitted in CASES:
        scores = [line.split("\t") for line in rows if line.startswith(f"scores\ttext={name}\t")]
        choices = emitted + ((EOS,) if len(emitted) < QUOTA else ())
        if len(emitted) > QUOTA or EOS in emitted or len(scores) != len(prompt) + len(emitted):
            raise ValueError(f"{name}: unexpected length or end token")
        for step, expected in enumerate(choices):
            place = len(prompt) - 1 + step
            _, _, which, token, words = scores[place]
            if which != f"place={place}" or token != f"token={(prompt + emitted)[place]}":
                raise ValueError(f"{name}: expected the scores of position {place}")
            values = [struct.unpack(">f", bytes.fromhex(word))[0] for word in words.split(",")]
            if len(values) != 5 or values.index(max(values)) != expected:
                raise ValueError(f"{name}: decision {step} does not select {expected}")
            out.append(f"{name}\t{step}\t{expected}\t{words}")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    args = parser.parse_args()
    fresh = record()
    if args.write:
        FILE.write_text(fresh, encoding="utf-8")
    elif FILE.read_bytes() != fresh.encode("utf-8"):
        raise SystemExit("greedy.tsv differs from the independent computation")
    print("S01: six decisions and 30 score words checked on the small model.")
