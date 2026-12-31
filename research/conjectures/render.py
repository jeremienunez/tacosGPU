"""Write the two files that falsify.py owns: the table of verdicts and the tree to read."""
import csv
import io
from collections import Counter

from tree import depth, ordered

FRENCH = {"refuted": "réfutée", "contested": "contestée", "standing": "tient", "untested": "à éprouver"}
MARK = {"refuted": "✗", "contested": "≈", "standing": "✓", "untested": "?"}
EVIDENCE = {"exact": "compte exact", "independent": "observations indépendantes",
            "repeats": "répétitions d'une seule session", "unpaired": "comparaison non appariée",
            "rule": "règle écrite avant la mesure"}
SUPPORT = {"one observation": "une seule observation", "replicated": "répliqué",
           "independent devices": "appareils indépendants"}
COLUMNS = ("id", "parent", "kind", "bears", "status", "evidence", "units", "against", "support", "observed",
           "threshold", "check", "files")
LEGEND = """
✗ réfutée : les données consignées contiennent ce que la conjecture interdit, aussi souvent que sa preuve le demande :
une fois pour un compte exact, dans deux observations indépendantes pour une mesure, autant de fois que sa règle le dit
pour un essai. ≈ contestée : elles le contiennent moins souvent, ou par les répétitions d'une seule session, ou par une
comparaison non appariée. ✓ tient : les données couvrent ce que le test demande, pouvaient la réfuter et ne l'ont pas
fait. ? à éprouver : aucune donnée, ou pas assez, ne peut encore la réfuter. « Écartée » : la branche ne pèse pas sur son
parent, dont la phrase est relue quand elle est réfutée ou contestée. « Appui » dit ce qui porte le verdict : une seule
observation, plusieurs, ou plusieurs appareils. Une observation est ce que le dossier compte pour une : un lancement du
navigateur, une campagne sur le téléphone, une requête, un texte.
"""


def table(nodes, status, verdicts, digests):
    """verdicts.csv: one row per node, in the order of the tree."""
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(COLUMNS)
    for node in ordered(nodes):
        found = verdicts.get(node["id"])
        files = "; ".join(f"{path}@{digests[path]}" for path in found.files) if found else ""
        writer.writerow((node["id"], node["parent"] or "", node["kind"], "yes" if node.get("bears", True) else "no",
                         status[node["id"]], node.get("evidence", {}).get("kind", ""), found.units if found else "",
                         found.against if found else "", found.support if found else "",
                         found.observed if found else "", node.get("threshold", ""), node.get("check") or "", files))
    return out.getvalue()


def reading_again(node):
    """What the review of a parent concluded, and the sentence it replaced."""
    kept = node.get("reviewed")
    if not kept:
        return []
    lines = [f"Phrase relue après {', '.join(kept['against'])} : {kept['why']}"]
    return lines + ([f"Phrase d'avant : {kept['before']}"] if "before" in kept else [])


def proof(node, found):
    """How many readings contradict the leaf, of what kind they are, and what carries the verdict."""
    text = f"{EVIDENCE[node['evidence']['kind']]}, {found.against} contre sur {found.units}"
    return text + (f", appui : {SUPPORT[found.support]}" if found.support else "")


def page(nodes, status, verdicts):
    """ARBRE.fr.md: the same verdicts as a tree, each leaf with what it forbids and what was read."""
    leaves = Counter(status[node["id"]] for node in nodes if node["kind"] == "leaf")
    lines = ["# Arbre des conjectures · état calculé", "",
             "Écrit par [falsify.py](falsify.py) à partir de [tree.json](tree.json) et des données consignées.",
             "Ne pas le modifier à la main : relancer le script. Lecture et suite dans [RESULTS.fr.md](RESULTS.fr.md).",
             "", "| Verdict des feuilles | Nombre |", "|---|---:|"]
    lines += [f"| {MARK[name]} {FRENCH[name]} | {leaves[name]} |" for name in FRENCH]
    lines += ["", " ".join(LEGEND.split()), ""]
    for node in ordered(nodes):
        pad = "  " * depth(nodes, node)
        name = status[node["id"]]
        aside = "" if node.get("bears", True) else " · écartée"
        if node.get("revised_by"):
            aside += f", remplacée par {node['revised_by']}"
        need = {"all": " · toutes ses branches", "any": " · une branche suffit", "leaf": ""}[node["kind"]]
        lines.append(f"{pad}- {MARK[name]} **{node['id']}** · {FRENCH[name]}{aside}{need} — {node['statement']}")
        lines += [f"{pad}  - {line}" for line in reading_again(node)]
        if node["kind"] != "leaf":
            continue
        found = verdicts[node["id"]]
        lines.append(f"{pad}  - Interdit : {node['forbids']}")
        if found.observed:
            lines.append(f"{pad}  - Relevé : {found.observed}")
        if found.units:
            lines.append(f"{pad}  - Preuve : {proof(node, found)}")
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
