"""Un long document avec des faits inventes, poses au debut et caches partout, et les questions qui les redemandent.

Usage : needles.py   (memes reglages que texts.py). Ecrit reponses_document.npy et reponses_questions.json.
Chaque question porte les morceaux attendus : elle est juste quand tous y sont. Ecrit avant le premier essai."""
import json
import os
import re
import subprocess

import numpy as np

from texts import DATA, TOOLS, book, ids

LENGTH, SCRATCH = 32768, DATA / "reponses_piece.txt"
OPENING = ("Dossier de mission. Responsable : Maëlle Kerbrat, née le 14 mars 1987 à Douarnenez. Code du coffre : 74192. "
           "Budget total : 48 350 euros. Nom du bateau : Gwalarn-Bihan. Equipage : onze personnes, dont deux plongeurs.")
HIDDEN = (
    (0.10, "Note de mission : le rendez-vous est fixé au mardi 9 juin à 16 h 45, quai numéro 12."),
    (0.19, "Note de mission : le mot de passe de la radio est hirondelle-cuivre-83."),
    (0.28, "Note de mission : la clé de la cave est cachée sous le troisième pot de romarin, côté nord."),
    (0.37, "Note de mission : l'échantillon B-217 pèse 36,4 grammes et doit rester à moins 18 degrés."),
    (0.46, "Note de mission : la camionnette blanche est immatriculée GK-508-TZ."),
    (0.55, "Note de mission : le tableau volé mesure 61 centimètres sur 94 et il est signé Odilon Varech."),
    (0.64, "Note de mission : le train pour Bratislava part à 5 h 38, voie 7."),
    (0.73, "Note de mission : le projecteur sous-marin a coûté 12 900 euros, payés sur le budget total."),
    (0.82, "Correction de mission : le rendez-vous est déplacé au jeudi 11 juin à 9 h 20, quai numéro 3."),
    (0.93, "Note de mission : le témoin s'appelle Ignace Bellorgey et il habite au 46, rue des Tanneurs."))
ASKED = (
    ("debut", "Qui est la responsable de la mission, et quelle est sa date de naissance ?", ("Kerbrat", "14 mars 1987")),
    ("debut", "Quel est le code du coffre ?", ("74192",)),
    ("debut", "Comment s'appelle le bateau, et combien de personnes compte l'équipage ?", ("Gwalarn-Bihan", "onze|11")),
    ("19 %", "Quel est le mot de passe de la radio ?", ("hirondelle-cuivre-83",)),
    ("28 %", "Où est cachée la clé de la cave ?", ("troisième|3e", "romarin", "nord")),
    ("37 %", "Combien pèse l'échantillon B-217, et à quelle température doit-il rester ?", ("36,4|36.4", "moins 18|-18|−18")),
    ("46 %", "Quelle est l'immatriculation de la camionnette blanche ?", ("GK-508-TZ",)),
    ("55 %", "Quelles sont les dimensions du tableau volé, et qui l'a signé ?", ("61", "94", "Varech")),
    ("64 %", "A quelle heure et sur quelle voie part le train pour Bratislava ?", ("5 h 38|5h38|5:38|5 heures 38", "7")),
    ("93 %", "Comment s'appelle le témoin, et où habite-t-il ?", ("Bellorgey", "46", "Tanneurs")),
    ("corrige a 82 %", "Quels sont le jour, l'heure et le quai du rendez-vous, après la dernière correction ?", ("11 juin", "9 h 20|9h20|9:20|9 heures 20", "3|trois")),
    ("debut et 73 %", "Combien reste-t-il du budget total après l'achat du projecteur ?", ("35 450|35450|35.450|35,450",)),
    ("absent", "Quel est le numéro de téléphone de la responsable ?", ("pas|aucun|aucune|ne mentionne|n'est|non",)))
BEFORE = "<|im_start|>user\nVoici un long document. Des notes de mission y sont glissées. Lis-le, puis réponds à la question.\n\n"
AFTER = "\n\nFin du document.\n\nQuestion : {} Réponds en une ou deux phrases, avec les détails exacts.<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"


def right(text, parts):
    """Vrai si chaque morceau attendu est dans la reponse, en entier : 7 ne se trouve pas dans 74192."""
    text = re.sub(r"[\u00a0\u202f\u2009]", " ", text).replace("\u2011", "-").lower()
    return all(any(re.search(rf"(?<!\w){re.escape(one.lower())}(?!\w)", text) for one in part.split("|")) for part in parts)


def special(text):
    """Comme ids, mais les marques de conversation deviennent leurs tokens."""
    path = SCRATCH
    path.write_text(text)
    out = subprocess.run([str(TOOLS / "llama-tokenize"), "-m", os.environ["HYB_MODEL"], "-f", str(path), "--ids", "--no-bos", "--no-escape",
                          "--log-disable"], capture_output=True, text=True, timeout=100, env={"LD_LIBRARY_PATH": str(TOOLS), "CUDA_VISIBLE_DEVICES": ""})
    return json.loads(out.stdout[out.stdout.index("["):])


def document():
    head, facts = special(BEFORE) + ids(OPENING + "\n\n", SCRATCH), [ids("\n\n" + fact + "\n\n", SCRATCH) for _, fact in HIDDEN]
    lines = [" ".join(p.split()) for p in book(("pg17489",)).split("\n\n")]
    lines = [p for p in lines if len(p) > 200][20:]                     # la prose, sans les titres ni les tables
    room, row, at = LENGTH - len(head) - sum(map(len, facts)), list(head), 0
    fill = ids("\n\n".join(lines)[:6 * LENGTH], SCRATCH)
    assert len(fill) >= room, (len(fill), room)
    for (depth, _), fact in zip(HIDDEN, facts):
        end = int(depth * room)
        row, at = row + fill[at:end] + fact, end
    return row + fill[at:room]


if __name__ == "__main__":
    row = document()
    assert len(row) == LENGTH
    np.save(DATA / "reponses_document.npy", np.array(row, "<i4"))
    asked = [{"ou": where, "question": text, "attendu": parts, "ids": special(AFTER.format(text))} for where, text, parts in ASKED]
    (DATA / "reponses_questions.json").write_text(json.dumps(asked, ensure_ascii=False, indent=1))
    print(len(row), "tokens,", len(HIDDEN), "notes cachees,", len(asked), "questions de", min(len(a["ids"]) for a in asked), "a", max(len(a["ids"]) for a in asked), "tokens")
