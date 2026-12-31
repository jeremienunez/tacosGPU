"""The tree of conjectures: read it, check its shape, carry the verdicts up to the root.

A node of kind `all` needs each of its children; `any` needs one of them; a `leaf` is
tested on the record. A child with `"bears": false` is shown and tested, and weighs
nothing on its parent: it is an alternative that was set aside, kept so that nobody
tries it again, with the conjecture that took its place in `revised_by`.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
KINDS = ("all", "any", "leaf")
WORST_FIRST = ("refuted", "contested", "untested", "standing")
BEST_FIRST = ("standing", "untested", "contested", "refuted")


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
        elif not any(child.get("bears", True) for child in children(nodes, node["id"])):
            raise ValueError(f"{node['id']}: no child bears on it")
        seen, cursor = set(), node
        while cursor["parent"] is not None:
            if cursor["id"] in seen:
                raise ValueError(f"{node['id']}: its parents form a loop")
            seen.add(cursor["id"])
            cursor = by_id[cursor["parent"]]
    return by_id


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
                status[node["id"]] = carry(node["kind"], bearing)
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
