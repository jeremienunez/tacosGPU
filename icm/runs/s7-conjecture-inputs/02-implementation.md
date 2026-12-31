# TG-017 · Integrity of the observations

The tests in `0d5a0e2` precede the corrections. They extend CJ07 and CJ08 in
[the feature](../../../features/conjectures.feature) and run as part of the existing
[mutation suite](../../../research/conjectures/tests/test_mutations.py) in CI.

| Change | Decision |
|---|---|
| `8184352` | X1 skips blank digests so coverage names the missing runs. Non-hex or wrong-length values are unreadable. M4 compares matching complete texts against the baseline. X3b describes a 56/56 match without computing a maximum over no gaps. |
| `eff58c3` | The current run supplies the observations to settlement, the review command and the check. The digest covers the reported figures, units, contradictions and support for each reviewed leaf. Rechecked the nine affected records against the stored measurements before updating their digests. |
| `94537e9` | Both paired CSV protocols require rounds 5 through 9 exactly once on each side. A partial campaign supplies no median to W3. Other complete campaigns can still contradict the claim. W1 and W2 keep their complete series. |

The reviews of X2, X3, W, W6, W7, N, M, H and B keep their statements and reasons.
This is a technical review of the evidence. The owner has not signed off the scientific
wording through this change. The digest follows the reported observations. A raw file
change that leaves those observations unchanged is still tracked separately by CJ01.

Run `python3 research/conjectures/tests/test_mutations.py`, `python3 scripts/check_conjectures.py`
and the full validation contract. No recorded measurement or target changed.
