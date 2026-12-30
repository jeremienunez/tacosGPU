"""Compare the tokens of the witness with those of a reference, and keep a base of hashes.

Nothing here knows an expected answer. A sequence is a list of token numbers; a base
holds only hashes of sequences, the settings of the run and the environment it ran in.
"""
import hashlib
import json
import pathlib
import re

HERE = pathlib.Path(__file__).parent
SETTINGS = json.loads((HERE / "settings.json").read_text())
NEAR_TIE, TO_EXPLAIN, ENDED = "near tie", "to explain", "end"
ENVIRONMENT = ("browser", "vendor", "architecture", "gpu", "driver")
ROW_FIELDS = ("request", "limit", "output")
HEXADECIMAL = "[0-9a-f]{%d}"
PLAYS = ("alone", "after_longer", "after_shorter", "after_cancelled", "again")


def digest(tokens):
    """The hash of a sequence: its numbers in decimal, one space between them."""
    return hashlib.sha256(" ".join(str(token) for token in tokens).encode()).hexdigest()


def first_gap(mine, theirs):
    """The first position where two sequences differ; a shorter one differs at its end."""
    for position, (own, other) in enumerate(zip(mine, theirs)):
        if own != other:
            return position
    return None if len(mine) == len(theirs) else min(len(mine), len(theirs))


def choice(sequence, position):
    """What a sequence chose at a position: a token, or its end."""
    return sequence[position] if position < len(sequence) else ENDED


def described(mine, theirs, ranked):
    """The first gap and nothing after it. `ranked` gives, for the common prefix, the
    candidates of the reference with their log-probabilities, best first."""
    position = first_gap(mine, theirs)
    if position is None:
        return None
    best = ranked(mine[:position])[:2]
    return {"position": position, "witness": choice(mine, position),
            "reference": choice(theirs, position), "candidates": [token for token, _ in best],
            "margin": best[0][1] - best[1][1] if len(best) == 2 else None}


def classed(gap, near_tie, ends=()):
    """A near tie only when the two choices are the two best candidates and the margin is
    under the threshold; anything else is to explain. A sequence that ended chose one of
    the tokens that end a generation."""
    ended = [token for token in gap["candidates"] if token in ends]
    both = {ended[0] if one == ENDED and ended else one for one in (gap["witness"], gap["reference"])}
    level = gap["margin"] is not None and gap["margin"] < near_tie
    return NEAR_TIE if level and both == set(gap["candidates"]) and len(both) == 2 else TO_EXPLAIN


def passes(gaps, near_tie, ends=()):
    """A model passes its control when none of its gaps is to explain."""
    return all(classed(gap, near_tie, ends) == NEAR_TIE for gap in gaps)


def isolation_faults(record, digits):
    """Why a control request was not replayed alike: a play missing or unlike the first,
    or a cancelled request that was not cancelled."""
    plays = record.get("plays", {})
    faults = [f"the play {name} is missing" for name in PLAYS if name not in plays]
    hexadecimal = re.compile(HEXADECIMAL % digits)
    faults += [f"the play {name} is not a hash" for name, output in plays.items()
               if not (isinstance(output, str) and hexadecimal.fullmatch(output))]
    faults += [f"the play {name} gave other tokens than the play {PLAYS[0]}"
               for name, output in plays.items() if output != plays.get(PLAYS[0])]
    if record.get("cancelled") is not True:
        faults.append("the request to cancel was not cancelled")
    return faults


def rows(requests, plays):
    """The requests in the order of a run: the first one played `plays` times, then each
    other once."""
    return [requests[0]] * plays + list(requests[1:])


def base_of(model, requests, outputs, settings, environment):
    """The base of a model: one row per request of the run, as hashes."""
    assert len(requests) == len(outputs), "one output per request of the run"
    return {"model": model, "settings": settings, "environment": environment,
            "rows": [{"request": digest(request["input"]), "limit": request["limit"],
                      "output": digest(output)} for request, output in zip(requests, outputs)]}


def base_faults(base, requests, digits):
    """Why a base cannot be kept: a hole, a row in excess, a missing environment, or
    anything that is not a hash."""
    faults = []
    wanted = [digest(request["input"]) for request in requests]
    found = [row.get("request") for row in base.get("rows", [])]
    for request in dict.fromkeys(wanted + found):
        if wanted.count(request) != found.count(request):
            faults.append(f"request {request}: {found.count(request)} rows for "
                          f"{wanted.count(request)} in the corpus")
    for name in ENVIRONMENT:
        if not base.get("environment", {}).get(name):
            faults.append(f"the environment does not say its {name}")
    if not base.get("settings"):
        faults.append("the base does not give the settings of its run")
    hexadecimal = re.compile(HEXADECIMAL % digits)
    for index, row in enumerate(base.get("rows", [])):
        if set(row) != set(ROW_FIELDS):
            faults.append(f"row {index} holds {sorted(row)}")
        elif not all(isinstance(row[name], str) and hexadecimal.fullmatch(row[name])
                     for name in ("request", "output")) or not isinstance(row["limit"], int):
            faults.append(f"row {index} holds something that is not a hash")
    return faults


def replay_faults(base, requests, outputs, environment):
    """A replay against its base. A changed environment is said before any gap, and then
    no row is compared: the witness is replayed in that environment first."""
    changed = [f"{name}: {base['environment'].get(name)} became {environment.get(name)}"
               for name in ENVIRONMENT if base["environment"].get(name) != environment.get(name)]
    if changed:
        return {"environment": changed, "rows": None}
    assert len(requests) == len(outputs) == len(base["rows"]), "one output per row of the base"
    return {"environment": [], "rows": [index for index, row in enumerate(base["rows"])
                                        if row["request"] != digest(requests[index]["input"])
                                        or row["output"] != digest(outputs[index])]}
