pass

Validation review, 2026-12-26.

`Core correctness` passed for `abd6c8a` with its six jobs, on the push
([52021468471](https://github.com/jeremienunez/tacosGPU/actions/runs/52021468471)) and on pull request 27 (#27) ([52021588032](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588032)); `Real model import` passed
on both architectures ([52021588039](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588039)). S02 to S07 pass on x86-64, on native ARM64, as
32-bit WebAssembly under WASI and with Rust 1.81, with each table of the classes of
characters. S08 passes on the real pinned file on x86-64 and on native ARM64, and fails
without the file. On both Linux runners the record of the small model is found again
line for line, and the record of the scores of BitGPU is rebuilt from its files fetched
at the pinned revision. `Reference runtime` did not start: none of its paths changed.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and no expected value was written
  by the engine: the [validation record](03-validation.md#where-the-expected-values-come-from) names where each comes from.
- S02 to S07 run in the default test run on x86-64, ARM64 and WASM32, and with the
  minimum Rust version. S08 runs on the real file on x86-64 and on native ARM64, and
  prints the same four distances on both and in the local run.
- The scripts run in CI on both Linux runners, under Python 3.12, and locally under
  3.9.25 and 3.12.16. The test of each alters each line of its record.
- The record holds the deliberate faults in the Rust code: 44, each caught, 15 of them
  by one scenario alone. Five would have passed the tests as first written: that was
  seen by reading, the tests gained their cases, and no series ran before.
- It holds the faults in the scripts: 32 in a first series, 31 caught. The one that
  passed changed nothing, because its control had an edge that no value reaches; the
  control now has an edge, the test holds it, and the 14 faults of that script are each
  caught.
- Every earlier record is found again in the same runs, and G01, M08, R05, V04, B07 and
  D08 pass on the real file.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy with the version of the CI, both WASM32 targets, and the lists of paths of the
  workflows.

Where the record says less than one could read, it says so: the local run of 35
commands is on the tree of `25e7f7e`, and after `abd6c8a` only what that commit touches
was run again locally; S08 ran once locally, before the commits of the code, and was
not run again there; equal largest distances on two architectures do not show equal
scores; three refusals are reached by no test; the times are one run each on shared
machines. The [limits](03-validation.md#limits-of-this-evidence) name what these runs do not show.

Review of pull request 27 (#27), 2026-12-26, on the commit that adds this paragraph, on
top of `ca2bf60`.

- The [section of the record](03-validation.md#review-of-pull-request-27-447316b-to-ca2bf60) says what ran and what did not: the commands
  that the changes touch, once, more widely than for remarks of the third priority
  because the fault is in the core; not the 35 commands nor the faults of the slice,
  and not S08 locally. The failures before the correction are local.
- S02 to S07 pass on x86-64, native ARM64, WASM32 and Rust 1.81 in [52026948801](https://github.com/jeremienunez/tacosGPU/actions/runs/52026948801) and
  [52026973571](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973571), and S08 on the real file on both architectures in [52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564), all on
  `ca2bf60`. The x86-64 job of the last one passed at its second attempt: the first
  stopped on a 503 answer of the server that holds the files of BitGPU.
- The control of the row is held where a count is 32 bits, by the `wasm-test` job
  alone: the record says so, and the seven faults in it pass natively.
- No figure is stated that no command printed or that S03 does not hold: 9,362 and
  9,363 tokens, 536,854,528 and 536,911,872 values, 39 paths, 83 altered workflows, 14
  faults.
