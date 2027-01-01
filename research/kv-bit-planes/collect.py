"""Range les lignes RES, CHIFFRES et PAGES des journaux dans measures.csv. Usage : collect.py dossier_des_journaux"""
import csv
import re
import sys
from pathlib import Path

rows = {}
for log in sorted(Path(sys.argv[1]).glob("*.log")):
    text = log.read_text()
    series = log.name.split(".")[0]
    for m in re.finditer(r"^RES (\S+)\s+accord\s+(\d+)/(\d+) \[.*?\] KL ([\d.]+) par texte \[.*?\] p95 ([\d.]+)", text, re.M):
        rows[series, log.name, m[1]] = [m[2], m[3], m[4], m[5], "", "", ""]
    for m in re.finditer(r"^CHIFFRES (\S+)\s+(\d+/\d+) nombres entiers (\d+/\d+)", text, re.M):
        if (series, log.name, m[1]) in rows:
            rows[series, log.name, m[1]][4] = m[3]
    for m in re.finditer(r"^PAGES (\S+) .*\[([\d.]+)\s+([\d.]+)\s*\]", text, re.M):
        rows[series, log.name, m[1]][5:] = [m[2], m[3]]
SETS = {"f2": "etranger 512", "l3": "long 2048", "j3": "projet 512", "j4": "projet 512", "c2": "projet 512"}
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(("textes", "fins", "cles/valeurs@part", "accords", "positions", "kl_moyenne", "kl_p95", "nombres_exacts", "pages16_touchees", "pages128_touchees"))
for (series, log, name), r in rows.items():
    fine = ("wush6/wush5" if series in ("f2", "l3") else "wush5/wush4") if "@" in name else ""
    out.writerow((SETS[series], fine, name, *r))
