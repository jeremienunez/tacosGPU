"""What makes the tree a check of the repository: every reason to fail, as one line each.

A contested or untested conjecture is a result and fails nothing. The check fails when the
tree no longer follows the record, when a claim the project keeps is refuted, when a parent was
not read again after a child it set aside was contradicted, when a leaf names a scenario that
does not exist, when the matrix announces a measured scenario too early, or when the rule of a
trial changed after its measure.
"""
import csv
import hashlib
import io
import re
from pathlib import Path

import tree
from review import due, fresh

HERE = Path(__file__).resolve().parent
AGAIN = "run python3 research/conjectures/falsify.py again"
TAG = re.compile(r"@(bdd_[a-z0-9_]+)")
LINK = re.compile(r"\[([^\]]+)\]\([^)]*\)")
NAME = re.compile(r"([A-Z]+)(\d+)(?:[–-][A-Z]*(\d+))?")


def changed(table, digest):
    """CJ01. Recorded files that are no longer the bytes the verdicts were computed from."""
    recorded, readers = {}, {}
    for row in csv.DictReader(io.StringIO(table)):
        for entry in filter(None, row["files"].split("; ")):
            path, short = entry.rsplit("@", 1)
            recorded[path] = short
            readers.setdefault(path, []).append(row["id"])
    failures = []
    for path in sorted(recorded):
        try:
            now = digest(path)
        except OSError:
            failures.append(f"{path} is missing; read by {', '.join(readers[path])}")
            continue
        if now != recorded[path]:
            failures.append(f"{path} changed since the verdicts were computed; "
                            f"read by {', '.join(readers[path])}: {AGAIN}")
    return failures


def stale(written, committed):
    """CJ01. The two computed files, when they are not what the tree and the record give."""
    return [f"{name} is out of date: {AGAIN}" for name in sorted(written) if committed.get(name) != written[name]]


def refuted(nodes, status):
    """CJ02. A refuted root, with the refuted leaves that weigh on it."""
    root = next(node for node in nodes if node["parent"] is None)
    if status[root["id"]] != "refuted":
        return []

    def below(node):
        if node["kind"] == "leaf":
            return [node["id"]]
        return [leaf for child in tree.children(nodes, node["id"])
                if child.get("bears", True) and status[child["id"]] == "refuted" for leaf in below(child)]

    return [f"the root {root['id']} is refuted by {', '.join(below(root))}: set each aside with its lesson "
            f"and the conjecture that replaces it"]


def unread(nodes, status):
    """CJ07. Parents whose sentence was not read again since a child that weighs nothing was contradicted."""
    failures = []
    for node in nodes:
        below = tree.children(nodes, node["id"])
        if status[node["id"]] != "refuted" and not fresh(node, below, status):
            names = ", ".join(child["id"] for child in due(node, below, status))
            failures.append(f"the sentence of {node['id']} was not read again after {names}: correct it, or say why it "
                            f"holds, then record the digest that python3 research/conjectures/review.py {node['id']} prints")
    return failures


def tags(features):
    """Every scenario tag of the feature files."""
    return {tag for path in sorted(Path(features).glob("*.feature"))
            for tag in TAG.findall(path.read_text(encoding="utf-8"))}


def unknown(nodes, known):
    """CJ04. Leaves that name a scenario the feature files do not hold."""
    return [f"{node['id']} names the scenario {tag}, which features/ does not hold"
            for node in nodes for tag in node.get("scenario", ()) if tag not in known]


def short(tag):
    """bdd_w03 is the row W03 of the matrix; bdd_s12_pinned_generation is the row S12."""
    return tag.split("_")[1].upper()


def rows(matrix):
    """The last cell of each row of the matrix, under each scenario name of its first cell."""
    found = {}
    for line in matrix.replace("\\|", "\0").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if not line.startswith("|") or len(cells) < 3:
            continue
        for part in re.split(r"[/,]", LINK.sub(r"\1", cells[0])):
            match = NAME.fullmatch(part.strip())
            if match:
                letters, first, last = match.groups()
                for number in range(int(first), int(last or first) + 1):
                    found[f"{letters}{number:0{len(first)}d}"] = cells[-1]
    return found


def weighs(nodes, node):
    by_id = {entry["id"]: entry for entry in nodes}
    while node is not None:
        if not node.get("bears", True):
            return False
        node = by_id.get(node["parent"])
    return True


def too_early(nodes, status, matrix, known):
    """CJ05. A scenario that the matrix gives as passed while a leaf that weighs does not stand."""
    table, failures = rows(matrix), []
    for node in nodes:
        for tag in node.get("scenario", ()):
            name = short(tag)
            if tag not in known or not weighs(nodes, node):
                continue
            if name not in table:
                failures.append(f"{node['id']} names {tag}, and docs/BDD.md has no row {name}")
            elif table[name].lstrip("[").startswith("Passed") and status[node["id"]] != "standing":
                failures.append(f"docs/BDD.md says Passed for {name}, and {node['id']} is {status[node['id']]}")
    return failures


def rule(text, trial):
    """The rule of a trial: its section of the rules file, and the SHA-256 of that section."""
    lines = text.split("\n")
    starts = [index for index, line in enumerate(lines) if re.match(rf"## \d+\. `{re.escape(trial)}`", line)]
    if len(starts) != 1:
        return None
    end = next((index for index in range(starts[0] + 1, len(lines)) if lines[index].startswith("## ")), len(lines))
    body = "\n".join(lines[starts[0]:end]).strip() + "\n"
    return hashlib.sha256(body.encode("utf-8")).hexdigest()


def rules(nodes, text):
    """CJ06. A trial without a recorded rule, or whose rule is no longer the recorded text."""
    failures = []
    for node in nodes:
        kept = node.get("rule")
        if not kept:
            if (node.get("check") or "").startswith("trial."):
                failures.append(f"{node['id']} is a trial and records no rule")
            continue
        now = rule(text, kept["trial"])
        if now is None:
            failures.append(f"{node['id']}: the rules file holds no single rule named {kept['trial']}")
        elif now != kept["sha256"]:
            failures.append(f"the rule of the trial {kept['trial']} changed after it was recorded "
                            f"({node['id']}): write a new trial under a new name")
    return failures


def judge(nodes, status, known, matrix, text):
    """Every reason to fail that the tree, its verdicts and three pages give."""
    return (refuted(nodes, status) + unread(nodes, status) + unknown(nodes, known)
            + too_early(nodes, status, matrix, known) + rules(nodes, text))


def review():
    """The whole check on a repository: its failures, and one line that sums up a pass."""
    import falsify  # here, so that the pure functions above load without the tests of the leaves
    from records import REPO, digest

    committed = {name: (HERE / name).read_text(encoding="utf-8") if (HERE / name).exists() else None
                 for name in falsify.OUTPUTS}
    failures = changed(committed["verdicts.csv"] or "id,files\n", digest)
    try:
        nodes, status, written = falsify.run()
    except (falsify.Unreadable, ValueError) as error:
        return failures + [str(error)], ""
    if not failures:
        failures = stale(written, committed)
    known = tags(REPO / "features")
    failures += judge(nodes, status, known, (REPO / "docs" / "BDD.md").read_text(encoding="utf-8"),
                      (HERE / "trials" / "criteria.md").read_text(encoding="utf-8"))
    leaves = [node for node in nodes if node["kind"] == "leaf"]
    root = next(node for node in nodes if node["parent"] is None)
    linked = {tag for node in leaves for tag in node.get("scenario", ())}
    return failures, (f"Conjectures: {len(leaves)} leaves follow the record, root {status[root['id']]}, "
                      f"{len(linked)} scenarios linked, {sum(1 for node in leaves if node.get('rule'))} trial rules kept.")


if __name__ == "__main__":  # python3 research/conjectures/gate.py <trial>: the digest a new trial leaf records
    import sys
    print(rule((HERE / "trials" / "criteria.md").read_text(encoding="utf-8"), sys.argv[1]))
