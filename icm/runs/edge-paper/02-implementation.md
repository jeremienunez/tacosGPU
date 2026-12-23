# Editable research report

[The article](../../../research/edge/paper/) compiles with BibTeX and TikZ.
The Python standard library generates the numeric inputs from the experiment summaries.
Run `python3 research/edge/paper/tables.py --check` to detect a stale file, then
compile `main.tex`. The [PDF job](../../../.github/workflows/edge-paper.yml)
checks references and layout, with read-only repository access. The Markdown
report stays accessible. The agent guide records the preference for future studies.
