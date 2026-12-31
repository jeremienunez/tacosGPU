"""The tree of conjectures: read it, check its shape, carry the verdicts up to the root.

A node of kind `all` needs each of its children; `any` needs one of them; a `leaf` is
tested on the record. A child with `"bears": false` is shown and tested, and weighs
nothing on its parent: it is an alternative that was set aside, kept so that nobody
tries it again, with the conjecture that took its place in `revised_by`. Its parent cannot
stand until its own sentence was read again: see review.py.
"""
import json
import re
from pathlib import Path

import evidence
import review

HERE = Path(__file__).resolve().parent
KINDS = ("all", "any", "leaf")
WORST_FIRST = ("refuted", "contested", "untested", "standing")
BEST_FIRST = ("standing", "untested", "contested", "refuted")
SCENARIO = re.compile(r"bdd_[a-z0-9_]+")
SHA256 = re.compile(r"[0-9a-f]{64}")


def load(path=HERE / "tree.json"):
    nodes = json.loads(Path(path).read_text(encoding="utf-8"))["conjectures"]
    validate(nodes)
    return nodes


def children(nodes, parent):
    return [node for node in nodes if node["parent"] == parent]


def validate(nodes):
    by_id = {}
    for node in nodes:
        for field in ("id", "parent", "kind", "statement"):
            if field not in node:
                raise ValueError(f"a conjecture has no {field}: {node}")
        if node["id"] in by_id:
            raise ValueError(f"two conjectures are named {node['id']}")
        if node["kind"] not in KINDS:
            raise ValueError(f"{node['id']}: unknown kind {node['kind']}")
        links(node)
        by_id[node["id"]] = node
    roots = [node["id"] for node in nodes if node["parent"] is None]
    if len(roots) != 1:
        raise ValueError(f"the tree needs one root, it has {roots}")
    for node in nodes:
        parent = node["parent"]
        if parent is not None and (parent not in by_id or by_id[parent]["kind"] == "leaf"):
            raise ValueError(f"{node['id']}: its parent {parent} is missing or is a leaf")
        if node.get("revised_by") is not None and node["revised_by"] not in by_id:
            raise ValueError(f"{node['id']}: revised by {node['revised_by']}, which does not exist")
        if node["kind"] == "leaf":
            if not node.get("forbids"):
                raise ValueError(f"{node['id']}: a conjecture must say what it forbids")
            if not node.get("check") and not node.get("next_test"):
                raise ValueError(f"{node['id']}: no test on the record and no test to run")
            evidence.declared(node)
        elif not any(child.get("bears", True) for child in children(nodes, node["id"])):
            raise ValueError(f"{node['id']}: no child bears on it")
        review.declared(node, children(nodes, node["id"]))
        seen, cursor = set(), node
        while cursor["parent"] is not None:
            if cursor["id"] in seen:
                raise ValueError(f"{node['id']}: its parents form a loop")
            seen.add(cursor["id"])
            cursor = by_id[cursor["parent"]]
    return by_id


def links(node):
    """A leaf may name the scenarios it tests, by whole tag, and the rule of its trial."""
    tags, rule = node.get("scenario"), node.get("rule")
    if tags is not None and (node["kind"] != "leaf" or not isinstance(tags, list) or not tags
                             or not all(isinstance(tag, str) and SCENARIO.fullmatch(tag) for tag in tags)):
        raise ValueError(f"{node['id']}: scenario is a list of whole tags such as bdd_w03, on a leaf")
    if rule is not None and (node["kind"] != "leaf" or not isinstance(rule, dict) or set(rule) != {"trial", "sha256"}
                             or not isinstance(rule["trial"], str) or not SHA256.fullmatch(str(rule["sha256"]))):
        raise ValueError(f"{node['id']}: rule names a trial and the SHA-256 of its text, on a leaf")


def carry(kind, statuses):
    """The status of a parent from those of the children that bear on it."""
    order = WORST_FIRST if kind == "all" else BEST_FIRST
    return next(status for status in order if status in statuses)


def settle(nodes, leaves):
    """Every node's status, from the status of each leaf."""
    status = {}

    def of(node):
        if node["id"] not in status:
            if node["kind"] == "leaf":
                status[node["id"]] = leaves[node["id"]]
            else:
                below = children(nodes, node["id"])
                for child in below:
                    of(child)
                bearing = [status[child["id"]] for child in below if child.get("bears", True)]
                carried = carry(node["kind"], bearing)
                status[node["id"]] = (carried if review.fresh(node, below, status)
                                      else carry("all", (carried, "contested")))
        return status[node["id"]]

    for node in nodes:
        of(node)
    return status


def depth(nodes, node):
    by_id = {entry["id"]: entry for entry in nodes}
    count = 0
    while node["parent"] is not None:
        node, count = by_id[node["parent"]], count + 1
    return count


def ordered(nodes):
    """The nodes from the root down, each one followed by its own branch."""
    result = []

    def walk(parent):
        for node in children(nodes, parent):
            result.append(node)
            walk(node["id"])

    walk(None)
    return result
