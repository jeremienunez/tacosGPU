# TG-017 · Check the evidence before aggregation and review

Correction of [#79](https://github.com/jeremienunez/tacosGPU/pull/79) at `e1c01a2` on
`correction/tg-013-competitor-baseline/pr-79`. #79 carries the tree from #72 to the feature
of [#73](https://github.com/jeremienunez/tacosGPU/pull/73). The requirement is to keep
[comparisons](../../../docs/PO.md) reproducible under NFR-06 and G4. No new performance claim.

## Implementation plan

1. Reproduce the three failures of [CJ07, CJ08 and CJ10](../../../features/conjectures.feature)
   with deterministic tests on copies of the repository records. Keep the tests in hosted CI.
2. X1, `research/baseline/oneplus.csv`. Validate each output digest before comparing it.
   A blank cannot support equality. A malformed digest must be reported. Preserve the refusal
   of unequal valid outputs and the untested verdict when the necessary rows are absent.
3. W3c, `research/prefill/decode.csv` and the paired groups in `research/prefill/oneplus.csv`.
   Require the recorded rounds 5 through 9 for each engine in each measured pair before a
   median is formed. A missing side or missing pair invalidates the series. Refuse duplicates.
   Test the missing BitGPU round 6 at 128 tokens on the RTX with KV sharing.
4. X3, `research/hybrid/engine/EXACTITUDE.md`. Bind the review of a contradicted child to
   the evidence behind it. A fifth 4B gap must require a new reading even if the child
   remains refuted. Retain the former sentences and reasons. Verify the reviews again.
5. Include the two related findings on #79. M4 needs matching baseline and protection
   data in `research/edge/data/probe512.json`. A 9B table with all 56 rows equal in
   `EXACTITUDE.md` must let X3b stand with zero gaps. Test both before changing the checks.
6. Check the real tree, the mutation suite, the ICM validation baseline and GitHub checks.
   Review the correction before merging it into #79, then check #79 again before merging
   into `feature/tg-013-web-context`. Leave #73 open for the owner.

## Limits

Python standard library, bounded by the recorded tables. Preserve the data, the thresholds,
the 65 conjectures and their current verdicts. No model run, new hardware measurement,
runtime change or external service for the passage search. The graph of dependencies and
the ranking of experiments remain separate research tasks.
