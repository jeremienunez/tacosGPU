pass

The staged changes affect documentation and local artwork only.
`python3 scripts/check_bdd.py` found 106 mapped tests and 11 planned
scenarios. `git diff --cached --check` passed. The CLI examples match
the L03 and L04 fixtures. Both themes loaded the expected artwork at
390, 600, 601 and 1,100 px in a local Chromium preview.

The same checks passed after adding both progress variants. The README
bar links to the roadmap. The TODO bar links to the web MVP section.
Both match the sprint plan.
