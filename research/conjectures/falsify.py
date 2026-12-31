"""Try to refute every conjecture of the tree on the data the repository has recorded.

    python3 research/conjectures/falsify.py            # writes verdicts.csv and ARBRE.fr.md
    python3 research/conjectures/falsify.py --check    # fails if either file is out of date

Nothing is measured here and no model is read: the same data give the same two files,
byte for byte. A verdict names the files it read and the first digits of their SHA-256.
"""
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import render  # noqa: E402
import tree  # noqa: E402
from checks import REGISTRY  # noqa: E402
from evidence import judge, verdict  # noqa: E402
from records import digest  # noqa: E402

OUTPUTS = {"verdicts.csv": None, "ARBRE.fr.md": None}
NOTHING = "aucune donnée consignée ne peut encore la réfuter"


class Unreadable(RuntimeError):
    """The test of a leaf could not read the record: a file or a quoted sentence is gone."""


def tested(node):
    """The verdict of one leaf: what its check read, weighed by what the leaf declares."""
    if not node.get("check"):
        return verdict("untested", NOTHING, 0)
    try:
        return judge(node, REGISTRY[node["check"]]())
    except (ArithmeticError, LookupError, OSError, ValueError) as error:
        raise Unreadable(f"{node['id']}: its test cannot read the record: {error}") from error


def verdicts(nodes):
    """Run the test of each leaf; a leaf without a test on the record is untested."""
    named = Counter(node["check"] for node in nodes if node.get("check"))
    unknown = sorted(set(named) - set(REGISTRY))
    unused = sorted(set(REGISTRY) - set(named))
    twice = sorted(name for name, count in named.items() if count > 1)
    if unknown or unused or twice:
        raise SystemExit(f"tests the tree names and nobody wrote: {unknown}; "
                         f"tests no conjecture uses: {unused}; tests used twice: {twice}")
    return {node["id"]: tested(node) for node in nodes if node["kind"] == "leaf"}


def run(path=HERE / "tree.json"):
    nodes = tree.load(path)
    found = verdicts(nodes)
    # Carry the actual findings through settlement, the gate and the review command.
    # Never read them from the authored tree or the previous verdicts.csv.
    nodes = [dict(node, observation=found.get(node["id"])) for node in nodes]
    status = tree.settle(nodes, {name: result.status for name, result in found.items()})
    digests = {name: digest(name) for result in found.values() for name in result.files}
    return nodes, status, {"verdicts.csv": render.table(nodes, status, found, digests),
                           "ARBRE.fr.md": render.page(nodes, status, found)}


def main(arguments):
    nodes, status, written = run()
    stale = [name for name, text in written.items()
             if not (HERE / name).exists() or (HERE / name).read_text(encoding="utf-8") != text]
    if "--check" in arguments:
        if stale:
            raise SystemExit(f"out of date, run falsify.py again: {', '.join(stale)}")
    else:
        for name, text in written.items():
            (HERE / name).write_text(text, encoding="utf-8")
    leaves = Counter(status[node["id"]] for node in nodes if node["kind"] == "leaf")
    root = next(node for node in nodes if node["parent"] is None)
    print(f"{sum(leaves.values())} conjectures tested on the record: " +
          ", ".join(f"{leaves[name]} {name}" for name in tree.WORST_FIRST))
    print(f"root {root['id']}: {status[root['id']]}")


if __name__ == "__main__":
    main(sys.argv[1:])
