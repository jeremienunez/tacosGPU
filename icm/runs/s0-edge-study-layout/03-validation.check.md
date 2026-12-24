pass

Review, 2026-12-24, commit `1ee6c2b` of [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13).

- Required baseline: the repository checks, the script tests and the six
  jobs of "Core correctness" passed on the commit, run [51636575180](https://github.com/jeremienunez/tacosGPU/actions/runs/51636575180). No file
  of the two crates changes.
- Scope acceptance: each row of the acceptance table of the [scope](01-scope.md)
  has its proof and its result in the [validation record](03-validation.md).
- The two workflows of the study passed on the branch, and their results
  equal those of a run on `main` started at the same minute, in every field
  that does not measure time.
- Each comparison was made before and after on the same machine, with a
  script: generators run again, syntax trees, fingerprints of output values,
  lines of results, captured vectors.
- The check of the layout was tested: its new case fails against the script
  of `main` and passes against this one.
- The logs were read, not only the green marks.

Limits of this pass: the published timings are not measured again; speed was
compared on one shared machine and shows no change, which is not a proof;
the dataset `--long` of the probe was not run. The validation record lists
what stays outside the repository.
