"""Rassemble les lignes des juges de modeles hybrides. Usage : collect.py dossier_des_journaux > measures.csv"""
import csv
import re
import sys
from pathlib import Path

LINE = re.compile(r"(\d+B) (\d+) texte (\d) (\S+)\s+accord\s+([\d.]+) %\s+perte ([\d.]+)\s+relu\s+([\d.]+) %\s+bon mot suivant ([\d.]+) %\s+chiffres (\d+)/(\d+)")

rows = {}
for log in sorted(Path(sys.argv[1]).glob("*.log")):
    for line in log.read_text(errors="replace").splitlines():
        found = LINE.match(line)
        if found:
            model, length, text, name, *figures = found.groups()
            rows[model, int(length), name, int(text)] = figures
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(("model", "positions", "cache", "text", "agreement_pct", "kl", "reread_pct", "next_token_pct", "digits_right", "digits"))
for key in sorted(rows):
    out.writerow((*key, *rows[key]))
