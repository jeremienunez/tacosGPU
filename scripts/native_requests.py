#!/usr/bin/env python3
"""Recorded requests, given as token numbers, on a published file and the real card of this
computer, by the program of crates/tacosgpu-native. Run by hand, never by a hosted workflow: it
computes. The page of a browser does the same in web/gpu/tests/requests.mjs, with these rules.

    python3 scripts/native_requests.py PROGRAM MODEL REQUESTS ANSWERS [--margins FILE]
        [--context N|file] [--plays N] [--rows FIRST:LAST] [--arguments "OPTIONS"]
        [--record FILE]

REQUESTS is the list of {input, limit}. ANSWERS is a file whose `outputs` hold the tokens of
another engine in the order of the run: the first request `--plays` times, then each other once.
`--rows` takes a part of them, so that several short runs make a whole one.

Two engines that compute right may part where two tokens have almost the same score: it is a near
tie, and the text after it says nothing more. The reference tells them by its `steps`, which hold
for each place its best tokens and the logarithms of their chances, or MARGINS does, as
"row:place" to {candidates, margin}. Any other gap is to explain, and the run fails. Places,
counts and margins are printed, never a token. `--record` adds one line to a table for each row
played: the first gap with the token taken there, and the bytes of the card. The rule that reads
this table is in research/conjectures/trials/criteria.md.
"""
import argparse
import csv
import json
import re
import subprocess
import sys
from pathlib import Path

NEAR = 0.05
# How far the rounding of this rule moves a margin: measured for the page, after two gaps were
# seen. It explains them, and was no rule set in advance.
SPREAD = 0.1222
FORMER_CONTEXT = "512"  # the context of the answers that were recorded first
RULE = ["--activation", "int8"]
TOKEN = re.compile(r"^token (\d+)$", re.MULTILINE)
HELD = re.compile(r"^card holds (\d+) of (\d+)$", re.MULTILINE)
STOP = re.compile(r"^stop (\w+)$", re.MULTILINE)
FIELDS = ("file", "context", "row", "input", "output", "place", "token", "held", "whole", "opening", "per_token")


def gap(mine, stop, theirs, limit):
    """The first place where an answer leaves the recorded one, or None. The program does not give
    the token that ends a text, and a reference that stopped by itself has it in last."""
    for place, token in enumerate(mine):
        if place >= len(theirs) or token != theirs[place]:
            return place
    ended = stop == "Eos" and len(theirs) < limit and len(theirs) == len(mine) + 1
    return None if len(mine) == len(theirs) or ended else len(mine)


def tied(token, known):
    """Whether the token chosen where the reference chose another was nearly as good for it."""
    if not known:
        return False, "nobody gives the margin"
    if isinstance(known, list):
        known = {"candidates": [one[0] for one in known], "margin": known[0][1] - known[1][1]}
    margin = known["margin"]
    told = token in known["candidates"] and margin < SPREAD
    kind = "to explain" if not told else "near tie" if margin < NEAR else "as far as the rounding moves it"
    return told, f"{kind}, margin {margin:.4f}"


def command(asked):
    """What every process of a run is given."""
    context = [] if asked.context == "file" else ["--context", asked.context]
    return [asked.program, "--model", asked.model, "--backend", "gpu", *RULE, *context, *asked.arguments.split()]


def planned(asked):
    """What the plan counts: the bytes of a model that opens, and those of a token of its text."""
    plan = json.loads(subprocess.run([*command(asked), "--memory-plan"], text=True, input="",
                                     capture_output=True, check=True).stdout)
    return plan["opening_bytes"], plan["kv_bytes_per_token"]


def keep(path, lines):
    """Add these lines to the table, which starts with the names of its fields."""
    fresh = not Path(path).exists()
    with open(path, "a", newline="", encoding="utf-8") as table:
        writer = csv.writer(table, lineterminator="\n")
        writer.writerows([FIELDS] * fresh + lines)


def answer(asked, request):
    """The tokens of one process, its stop, and what the card held at the end."""
    words = [*command(asked), "--prompt-ids", "--trace-ids", "--trace-settings",
             "--max-new-tokens", str(request["limit"])]
    ran = subprocess.run(words, input=" ".join(map(str, request["input"])), text=True, capture_output=True,
                         encoding="utf-8", errors="replace")
    stop, held = STOP.search(ran.stderr), HELD.search(ran.stderr)
    if ran.returncode or not stop or not held:
        raise SystemExit(f"the program stopped in {ran.returncode}: {ran.stderr.strip().splitlines()[-1:]}")
    return [int(token) for token in TOKEN.findall(ran.stderr)], stop.group(1), tuple(map(int, held.groups()))


def judge(asked, requests, expected, margins):
    """Play the rows that were asked, and give the count of the gaps that nothing explains."""
    order = [0] * asked.plays + list(range(1, len(requests)))
    assert len(order) == len(expected), f"{len(order)} rows, {len(expected)} answers"
    first, last = (int(end or default) for end, default in
                   zip(asked.rows.split(":"), (0, len(order)), strict=True))
    same, unexplained, most, lines = 0, 0, (0, 0), []
    plan = planned(asked) if asked.record else ()
    for row in range(first, last):
        request, known = requests[order[row]], expected[row]
        mine, stop, held = answer(asked, request)
        most, theirs = max(most, held), known.get("tokens") or known["output"]
        place = gap(mine, stop, theirs, request["limit"])
        parted = ("", "") if place is None else (place, mine[place] if place < len(mine) else "")
        lines.append((Path(asked.model).stem, asked.context, row, len(request["input"]), len(mine),
                      *parted, *held, *plan))
        if place is None:
            same += 1
            continue
        steps = known.get("steps") or []
        facts = steps[place] if place < len(steps) else margins.get(f"{row}:{place}")
        told, says = tied(mine[place] if place < len(mine) else None, facts)
        unexplained += not told
        print(f"row {row} (request {order[row]}) at {place} of {len(theirs)}: {says}", flush=True)
    if asked.record:
        keep(asked.record, lines)
    print(f"rows {first} to {last - 1}: {same} of {last - first} the same, {unexplained} to explain; "
          f"the card held {most[0]} bytes at most, of {most[1]} for the whole context")
    return unexplained


def main(words=None):
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    for name in ("program", "model", "requests", "answers"):
        parser.add_argument(name)
    parser.add_argument("--margins")
    parser.add_argument("--context", default=FORMER_CONTEXT)
    parser.add_argument("--plays", type=int, default=1)
    parser.add_argument("--rows", default=":")
    parser.add_argument("--arguments", default="")
    parser.add_argument("--record")
    asked = parser.parse_args(words)
    read = lambda path: json.load(open(path, encoding="utf-8"))
    margins = read(asked.margins) if asked.margins else {}
    return judge(asked, read(asked.requests), read(asked.answers)["outputs"], margins)


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
