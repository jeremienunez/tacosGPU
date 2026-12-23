# Reproduction checks

The [article revision](https://github.com/jeremienunez/tacosGPU/commit/10012b3172fb8c07ae4f950ba10506830366ff92)
uses the measurements archived at f4a318d. On Linux x86-64, Python 3.12.16,
NumPy 2.3.5 and OPENBLAS_NUM_THREADS=1, in a copy of the experiment directory:

- `python3 test_lab.py -v` passed ten numerical tests. `analyze.py`, `dispatch.py`
  and `attention.py` reproduced summary.csv, memory.csv, policies.csv and
  attention.csv byte for byte. No model or target measurements were repeated.
- `python3 tables.py --check` passed on the sources, failed on a deliberately
  edited copy of results.tex, and passed again after regeneration.
- Tectonic 0.17.0 with BibTeX built the article and an independently unpacked
  source archive. Both PDFs had identical extracted text. All seven A4 pages
  were reviewed visually. The final log has no unresolved citations, missing
  characters or overfull boxes. Narrative conclusions still need human review.
- Local registry, oracle and ICM checks passed. [Core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51401967611)
  passed the native workspace tests and release builds on ARM64 and x86-64
  and the WASM compilation check. No Rust files or BDD statuses changed.
- [TeX Live on Ubuntu](https://github.com/jeremienunez/tacosGPU/actions/runs/51401967662)
  ran latexmk with pdfLaTeX, checked the final log and uploaded the seven-page PDF.
