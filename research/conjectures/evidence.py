"""From readings to a verdict: the one rule that every leaf follows.

A check only says what it read: a list of readings, each with its labels and whether it holds
what the conjecture forbids. The leaf says, in tree.json, what kind of evidence these readings
are (`evidence`) and what they must cover (`needs`). No check decides a status by itself.

`session` is what the record counts as one observation: a launch of the browser, a campaign on
the phone, a request, a text. Repeats inside it share its errors and its heat, and count once.
"""
from itertools import product
from typing import Callable, NamedTuple

# refuted: the record holds what the conjecture forbids, as often as its kind of evidence asks.
# contested: the record holds it, and its evidence is too weak to refute.
# standing: the data cover what the leaf needs, could have contradicted it and did not.
# untested: nothing recorded, or not enough of it, can contradict it yet.
STATUSES = ("refuted", "contested", "standing", "untested")
# How many independent units must contradict to refute; None: they only contest.
KINDS = {"exact": 1, "independent": 2, "repeats": None, "unpaired": None, "rule": None}
SUPPORT = ("one observation", "replicated", "independent devices")
UNIT = ("device", "session")


class Reading(NamedTuple):
    against: bool
    labels: dict


class Found(NamedTuple):
    readings: list
    text: Callable
    files: tuple


class Verdict(NamedTuple):
    status: str
    observed: str
    units: int
    files: tuple
    against: int = 0
    support: str = ""


def reading(against, **labels):
    return Reading(bool(against), {name: str(value) for name, value in labels.items()})


def found(readings, text, *files):
    """What a check read; `text` writes the sentence, and is called only once there is something to say."""
    return Found(list(readings), text, files)


def verdict(status, observed, units, *files, against=0, support=""):
    if status not in STATUSES:
        raise ValueError(f"unknown status {status!r}")
    return Verdict(status, observed, units, tuple(files), against, support)


def _names(value):
    return isinstance(value, list) and bool(value) and all(isinstance(name, str) and name for name in value)


def declared(node):
    """Refuse a leaf that does not say what its evidence is, or what its test must cover."""
    kind = node.get("evidence")
    if (not isinstance(kind, dict) or kind.get("kind") not in KINDS or set(kind) - {"kind", "by", "within", "refutes"}
            or not all(_names(kind[key]) for key in ("by", "within") if key in kind)):
        raise ValueError(f"{node['id']}: evidence names a kind among {', '.join(KINDS)}, and the labels it counts by")
    ruled = kind["kind"] == "rule"
    if ruled != ("refutes" in kind) or (ruled and not (isinstance(kind["refutes"], int) and kind["refutes"] > 0)):
        raise ValueError(f"{node['id']}: only a rule written before the measure sets how many refute, and it must")
    if ruled and node.get("check") and not node.get("rule"):
        raise ValueError(f"{node['id']}: its evidence follows a rule, and it records none")
    needs = node.get("needs")
    if node.get("check") and not (isinstance(needs, list) and needs and all(
            isinstance(block, dict) and block and all(_names(values) or ".." in values for values in block.values())
            for block in needs)):
        raise ValueError(f"{node['id']}: needs lists the cells that its test must read, such as device and session")


def cells(block):
    """Every cell of a block of needs: the product of its values, where "1..3" is a range."""
    def values(entry):
        if isinstance(entry, str):
            first, last = entry.split("..")
            return [str(number) for number in range(int(first), int(last) + 1)]
        return entry
    return [dict(zip(block, cell)) for cell in product(*map(values, block.values()))]


def missing(needs, readings):
    """The required cells that no reading fills."""
    gaps = []
    for block in needs:
        held = {tuple(entry.labels.get(name) for name in block) for entry in readings}
        gaps += [cell for cell in cells(block) if tuple(cell.values()) not in held]
    return gaps


def _units(readings, names):
    return {tuple(entry.labels[name] for name in names) for entry in readings}


def _contradicted(kind, against):
    """refuted or contested, by the number of independent units that contradict."""
    needed = kind.get("refutes") or KINDS[kind["kind"]]
    groups = {}
    for entry in against:
        group = tuple(entry.labels[name] for name in kind.get("within", ()))
        groups.setdefault(group, []).append(entry)
    most = max(len(_units(group, kind.get("by", UNIT))) for group in groups.values())
    return "refuted" if needed and most >= needed else "contested"


def support(readings):
    """How a verdict is held: by one observation, several, or several devices."""
    devices, observations = _units(readings, ("device",)), _units(readings, UNIT)
    return SUPPORT[2] if len(devices) > 1 else SUPPORT[1] if len(observations) > 1 else SUPPORT[0]


def _sentence(data, gaps):
    try:
        text = data.text()
    except (ArithmeticError, LookupError, ValueError):
        if not gaps:          # on whole data, a sentence that fails is a defect of the check
            raise
        text = "relevé incomplet"
    if not gaps:
        return text
    named = ", ".join(" ".join(f"{name}={value}" for name, value in cell.items()) for cell in gaps[:3])
    return f"{text} ; il manque : {named}" + (f" et {len(gaps) - 3} autres" if len(gaps) > 3 else "")


def judge(node, data):
    """The verdict of a leaf on what its check read."""
    kind, readings = node["evidence"], data.readings
    if kind["kind"] == "repeats" and len(_units(readings, UNIT)) > 1:
        raise ValueError("its evidence is declared as repeats of one session, and the record holds several")
    gaps = missing(node["needs"], readings)
    against = [entry for entry in readings if entry.against]
    if against:
        status = _contradicted(kind, against)
    else:
        status = "untested" if gaps or not readings else "standing"
    held = "" if status == "untested" else support(against or readings)
    return verdict(status, _sentence(data, gaps), len(readings), *data.files, against=len(against), support=held)
