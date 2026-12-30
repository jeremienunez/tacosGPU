#!/usr/bin/env python3
"""Write or check the records of the hybrid reference.

    hybrid_records.py --write <directory>
    hybrid_records.py --check <directory>

One record per small model and per activation rule: the states of its text after the
lookup, after each block and after the last normalization, the output scores, the memory
of each block after the last token, then the first choices. A value is the 32-bit float
nearest to the 64-bit result. Before a record is written, the two writings of the
reference must agree, no rounding may sit on a tie and no choice may be a near draw: the
bounds are named in fixtures/hybrid/tolerances.tsv. fixtures/hybrid/README.md describes
the lines, and docs/HYBRID.md the graph. The records of configuration of the small
models are written with them, and those of the pinned files, which
hybrid_configuration.py writes from a file, are checked against their own first part.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import argparse
import hashlib
import struct
import sys
from functools import lru_cache
from pathlib import Path

import hybrid_cases
import hybrid_attention_cases
import hybrid_configuration
import hybrid_parts
import hybrid_recurrence_cases
import hybrid_small
from hybrid_compare import OBSERVED, Refused, compare, over
from hybrid_model import Model
from hybrid_reference import Rule, forward
from hybrid_steps import Session

RULES = ("float", "int8/32")
HEADER = ("# The states of the small hybrid model {} under the activation rule {}.",
          "# Written by scripts/hybrid_records.py from fixtures/hybrid/models.tsv: do not edit by hand.",
          "# The lines and their fields are described in fixtures/hybrid/README.md.")
NOTE = ("# What the script says of each bound of tolerances.tsv: a measure and where, or why none.",
        "# Written by scripts/hybrid_records.py: do not edit by hand.",
        # The second writing uses the sums and the exponential of the machine on purpose.
        "two_writings\theld at each run\tthe gap depends on the machine and is printed",
        "states\theld at each run\tby the Rust tests of scenarios h05 to h08, and h30 on the real files",
        "ternary_sums\theld at each run\tby the Rust tests of scenarios q20 and q22",
        "rotation\theld at each run\tby the Rust tests of scenarios h02 and h12")
GROUPS, RECURRENCE, ATTENTION = "int8_groups.tsv", "recurrence_cases.tsv", "attention_cases.tsv"


def best(scores, size):
    """For each row of scores: its first choice, and its lead over the second."""
    found = []
    for start in range(0, len(scores), size):
        row = scores[start:start + size]
        order = sorted(range(size), key=lambda token: (-row[token], token))
        found.append((order[0], row[order[0]] - row[order[1]]))
    return found


@lru_cache(maxsize=None)
def passes(name, label):
    """Both writings of one model under one rule, and what a record needs of them."""
    s = hybrid_small.settings()[name]
    data = hybrid_small.build(s, name)
    model = Model(data)
    ids = [int(token) for token in s["text"].split(",")]
    rule = Rule(label)
    whole = forward(model, ids, rule)
    session = Session(model, label)
    session.parts, session.near = ({} if name in hybrid_parts.TRACED else None), hybrid_parts.near()
    for token in ids:
        scores = session.step(token)
    (steps, kept), session.parts, generated = (session.states(), session.parts), None, []
    for _ in range(s["generated"]):
        generated.append(best(scores, model.vocabulary)[0][0])
        scores = session.step(generated[-1])
    longer = best(forward(model, ids + generated[:-1], rule)["scores"], model.vocabulary)
    if [token for token, _ in longer[len(ids) - 1:]] != generated:
        raise Refused(f"model {name}, rule {label}: the two writings do not choose the same tokens")
    facts = {"model": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
             "text": ids, "choices": [token for token, _ in longer[:len(ids)]],
             "generated": generated, "lead": min(lead for _, lead in longer),
             "tie": rule.margin if rule.group else None, "shape": model, "kept": kept, "ties": session.ties}
    return ({"activation": label, "states": whole}, {"activation": label, "states": steps}, facts)


def held(name, label):
    """What must be true before a record is written; gives the gap of the two writings."""
    whole, steps, facts = passes(name, label)
    try:
        seen = compare(steps, whole, "two_writings")
        over("first_choice", facts["lead"])
        if facts["tie"] is not None:
            over("closest_tie", facts["tie"])
    except Refused as why:
        raise Refused(f"model {name}, rule {label}: {why}") from None
    return seen


def lines(name, label):
    """The lines of a record."""
    held(name, label)
    whole, _, facts = passes(name, label)
    word = lambda value: struct.pack(">f", value).hex()
    listed = lambda tokens: ",".join(map(str, tokens))
    out = [line.format(name, label) for line in HEADER]
    out.append(f"model\t{name}\tbytes={facts['bytes']}\tsha256={facts['sha256']}")
    out.append(f"activation\t{label}")
    out.append(f"text\t{listed(facts['text'])}")
    for state, values in whole["states"].items():
        out.append(f"state\t{state}\t{len(values)}\t{''.join(map(word, values))}")
    out.append(f"choices\t{listed(facts['choices'])}")
    out.append(f"generated\t{listed(facts['generated'])}")
    out.append(f"smallest_lead\t{word(facts['lead'])}")
    return out + hybrid_parts.session(name, facts)


def parse(text):
    """A record as `compare` takes it: its activation rule, its states, its other lines."""
    found = {"states": {}}
    for line in text.splitlines():
        fields = line.split("\t")
        if fields[0] == "state":
            data = bytes.fromhex(fields[3])
            found["states"][fields[1]] = list(struct.unpack(f">{len(data) // 4}f", data))
        elif not line.startswith("#"):
            found[fields[0]] = fields[1]
    return found


def files():
    """Every file that this script writes, its name and its lines, then the largest gap of
    the two writings on this machine."""
    out, seen = {}, []
    for name in hybrid_small.settings():
        for label in RULES:
            out[f"{name}_{label.partition('/')[0]}.tsv"] = lines(name, label)
            seen.append((held(name, label), passes(name, label)[2], f"model {name}, rule {label}"))
            if name in hybrid_parts.TRACED:
                out[f"parts_{name}_{label.partition('/')[0]}.tsv"] = hybrid_parts.lines(name, label, seen[-1][1])
    out.update(hybrid_configuration.small())
    out[GROUPS], out[RECURRENCE], out[OBSERVED] = hybrid_cases.groups(), hybrid_recurrence_cases.lines(), list(NOTE)
    out[ATTENTION] = hybrid_attention_cases.lines()
    _, facts, where = min((row for row in seen if row[1]["tie"] is not None), key=lambda row: row[1]["tie"])
    out[OBSERVED].append(f"closest_tie\tsmallest {facts['tie']:.1e}\t{where}")
    _, facts, where = min(seen, key=lambda row: row[1]["lead"])
    out[OBSERVED].append(f"first_choice\tsmallest {facts['lead']:.1e}\t{where}")
    near = ["{} of {} in the parts of model {}".format(*hybrid_parts.listed(facts), facts["model"])
            for _, facts, _ in seen if facts["ties"] and facts["kept"] is not None]
    near += ["{} over the session of model {}".format(
        sum(int(line.split("\t")[2]) for line in hybrid_parts.session(where, facts)), facts["model"])
        for _, facts, where in seen if facts["ties"]]
    out[OBSERVED].append(f"near_tie\troundings listed: {', '.join(near)}\trule {RULES[1]}")
    gap, _, where = max(seen, key=lambda row: row[0])
    return out, f"{gap:.1e} ({where})"


def differing(directory, wanted):
    """The first file of a directory that is not as wanted, with its first different line."""
    for name, content in wanted.items():
        path = directory / name
        kept = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
        if kept != content:
            same = 0
            while same < min(len(kept), len(content)) and kept[same] == content[same]:
                same += 1
            shown = kept[same][:60] if same < len(kept) else "no line"
            return f"{path} differs from line {same + 1}: {shown!r}"
    return ""


def main():
    parser = argparse.ArgumentParser()
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    options = parser.parse_args()
    try:
        wanted, gap = files()
    except Refused as why:
        sys.exit(f"hybrid_records.py: {why}")
    if options.check:
        why = differing(options.check, wanted) or hybrid_configuration.stale(options.check)
        if why:
            sys.exit(f"hybrid_records.py: {why}")
    for name, content in wanted.items() if options.write else ():
        (options.write / name).write_text("\n".join(content) + "\n", encoding="utf-8")
    print(f"hybrid_records.py: {len(wanted)} files {'written' if options.write else 'reproduced'}; "
          f"on this machine the two writings differ by {gap} at most")


if __name__ == "__main__":
    main()
