"""When a child was contradicted and does not weigh, the sentence of its parent must be read again.

    python3 research/conjectures/review.py X3    # what to read, and the digest to record

A child with `"bears": false` weighs nothing on its parent, nor does one way that failed when another
is enough (`any`): the parent could stay green while its own sentence still says what the child was
refuted for. The parent therefore records a review: `against`, the children it was read against;
`why`, what the reading concluded; `before`, the former sentence when it was corrected; `sha256`,
the digest of its sentence, of theirs, their verdicts and the observed figures. Any later change of one of these, or
one more contradicted child, makes the review out of date, and tree.settle does not let the parent
stand. A corrected sentence sends the review one level up.
"""
import hashlib
import json
import re

CONTRADICTED = ("refuted", "contested")
FIELDS = {"against", "why", "before", "sha256"}


def _failed(node, child, status):
    """A child that was contradicted without weighing on this parent."""
    return status[child["id"]] in CONTRADICTED and (node["kind"] == "any" or not child.get("bears", True))


def digest(node, against, status):
    """Bind the reviewed statements to the verdicts and observations they cite."""
    lines = [node["statement"]]
    for child in against:
        result = status[child["id"]] if _failed(node, child, status) else "corrected"
        lines.append(f"{child['id']} {result} {child['statement']}")
        observation = child.get("observation")
        if observation is not None:
            facts = (observation.observed, observation.units, observation.against, observation.support)
            lines.append(json.dumps(facts, ensure_ascii=False))
    return hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()


def due(node, below, status):
    """The children that a parent must have been read against."""
    return [child for child in below if _failed(node, child, status) or "before" in child.get("reviewed", {})]


def fresh(node, below, status):
    """Whether the sentence of this parent was read against all of them, as they are written now."""
    against = due(node, below, status)
    kept = node.get("reviewed", {})
    return not against or (kept.get("against") == [child["id"] for child in against]
                           and kept.get("sha256") == digest(node, against, status))


def declared(node, below):
    """Refuse a review that does not say what it read, what it concluded or what the sentence was."""
    kept = node.get("reviewed")
    if kept is None:
        return
    names = {child["id"] for child in below}
    if (not isinstance(kept, dict) or set(kept) - FIELDS or not kept.get("why") or not kept.get("against")
            or not set(kept["against"]) <= names or not re.fullmatch(r"[0-9a-f]{64}", str(kept.get("sha256")))):
        raise ValueError(f"{node['id']}: reviewed names the children it was read against, why, and a SHA-256")
    if "before" in kept and kept["before"] in ("", node["statement"]):
        raise ValueError(f"{node['id']}: before is the former sentence, and it must differ from the present one")


if __name__ == "__main__":
    import sys

    import falsify
    import tree
    nodes, status, _ = falsify.run()
    node = next(entry for entry in nodes if entry["id"] == sys.argv[1])
    against = due(node, tree.children(nodes, node["id"]), status)
    print(f"{node['id']}: {node['statement']}")
    for child in against:
        print(f"  {child['id']}, {status[child['id']]}: {child['statement']}")
        if child.get("observation") is not None:
            print(f"    {child['observation'].observed}")
    print(digest(node, against, status) if against else "nothing to read again")
