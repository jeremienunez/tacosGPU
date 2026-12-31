"""Write the two files that falsify.py owns: the table of verdicts and the tree to read."""
import csv
import io
from collections import Counter

from tree import depth, ordered

FRENCH = {"refuted": "réfutée", "contested": "contestée", "standing": "tient", "untested": "à éprouver"}
MARK = {"refuted": "✗", "contested": "≈", "standing": "✓", "untested": "?"}
COLUMNS = ("id", "parent", "kind", "bears", "status", "units", "observed", "threshold", "check", "files")


def table(nodes, status, verdicts, digests):
    """verdicts.csv: one row per node, in the order of the tree."""
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(COLUMNS)
    for node in ordered(nodes):
        found = verdicts.get(node["id"])
        files = "; ".join(f"{path}@{digests[path]}" for path in found.files) if found else ""
        writer.writerow((node["id"], node["parent"] or "", node["kind"], "yes" if node.get("bears", True) else "no",
                         status[node["id"]], found.units if found else "", found.observed if found else "",
                         node.get("threshold", ""), node.get("check") or "", files))
    return out.getvalue()


def page(nodes, status, verdicts):
    """ARBRE.fr.md: the same verdicts as a tree, each leaf with what it forbids and what was read."""
    leaves = Counter(status[node["id"]] for node in nodes if node["kind"] == "leaf")
    lines = ["# Arbre des conjectures · état calculé", "",
             "Écrit par [falsify.py](falsify.py) à partir de [tree.json](tree.json) et des données consignées.",
             "Ne pas le modifier à la main : relancer le script. Lecture et suite dans [RESULTS.fr.md](RESULTS.fr.md).",
             "", "| Verdict des feuilles | Nombre |", "|---|---:|"]
    lines += [f"| {MARK[name]} {FRENCH[name]} | {leaves[name]} |" for name in FRENCH]
    lines += ["", "✗ réfutée : les données consignées contiennent ce que la conjecture interdit, au moins deux fois "
              "ou par un compte exact. ≈ contestée : une seule fois, ou par une comparaison non appariée. "
              "✓ tient : le test pouvait la réfuter et ne l'a pas fait. ? à éprouver : aucune donnée ne peut "
              "encore la réfuter. « Écartée » : la branche ne pèse pas sur son parent.", ""]
    for node in ordered(nodes):
        pad = "  " * depth(nodes, node)
        name = status[node["id"]]
        aside = "" if node.get("bears", True) else " · écartée"
        if node.get("revised_by"):
            aside += f", remplacée par {node['revised_by']}"
        need = {"all": " · toutes ses branches", "any": " · une branche suffit", "leaf": ""}[node["kind"]]
        lines.append(f"{pad}- {MARK[name]} **{node['id']}** · {FRENCH[name]}{aside}{need} — {node['statement']}")
        if node["kind"] != "leaf":
            continue
        found = verdicts[node["id"]]
        lines.append(f"{pad}  - Interdit : {node['forbids']}")
        if found.observed:
            units = f" ({found.units} unités)" if found.units else ""
            lines.append(f"{pad}  - Relevé : {found.observed}{units}")
        if node.get("threshold"):
            lines.append(f"{pad}  - Seuil : {node['threshold']}")
        if node.get("rule"):
            lines.append(f"{pad}  - Règle écrite avant la mesure : essai `{node['rule']['trial']}` de "
                         f"[criteria.md](trials/criteria.md), empreinte {node['rule']['sha256'][:12]}")
        if node.get("scenario"):
            lines.append(f"{pad}  - Scénario : " + ", ".join(f"`{tag}`" for tag in node["scenario"]))
        if found.files:
            lines.append(f"{pad}  - Données : " + ", ".join(f"[{path.split('/')[-1]}](../../{path})"
                                                            for path in found.files))
        if node.get("lesson"):
            lines.append(f"{pad}  - Leçon : {node['lesson']}")
        if node.get("next_test"):
            lines.append(f"{pad}  - Test suivant : {node['next_test']}")
    return "\n".join(lines) + "\n"
