pass

Validation review, 2026-12-27.

`Core correctness` passed for `6ab2487` with its six jobs, on the push
([52083212208](https://github.com/jeremienunez/tacosGPU/actions/runs/52083212208)) and on pull request 29 (#29) ([52083339867](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339867)); `Reference runtime` passed
on both architectures ([52083339744](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339744)), and `Real model import` on both ([52083339745](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339745)). X01 to
X09 pass on x86-64, on native ARM64, as 32-bit WebAssembly under WASI and with Rust
1.81, with each table of the classes of characters. X10 passes on the real pinned file
on x86-64 and on native ARM64, and fails without the file. On both Linux runners
llama.cpp, built at the pinned revision, writes both records of the conversations again
line for line, and the record of the fingerprints is found again.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and no expected value was written
  by the engine: the [validation record](03-validation.md#where-the-expected-values-come-from) names where each comes from.
- X01 to X09 run in the default test run on x86-64, ARM64 and WASM32, and with the
  minimum Rust version. X10 runs on the real file on x86-64 and on native ARM64, and
  prints the same four scores on both and in the local run.
- The reference program is built and run in the "Reference runtime" workflow on both
  architectures and finds both records again, 374 and 356 lines. The test of its script
  runs there with the pinned template, and says so.
- The scripts run in CI on both Linux runners, under Python 3.12, and locally under
  3.9.25 and 3.12.16, with the same output.
- The scope said that the test of the script removes each of its controls alone. It
  does not: the test gives the script cases to refuse. The controls were removed by
  hand, in this validation, as the [implementation record](02-implementation.md#against-the-scope) says.
- The record holds the deliberate faults in the Rust code: 72, of which 71 are caught
  and one changes nothing, a bound that no length reaches exactly. Eight are in controls
  that only a 32-bit count reaches, and ran as WASM32. The whole series ran once more on
  the sources of `6ab2487`.
- It holds the faults in the scripts: 43 in a first series, 38 caught. Four of the five
  that passed showed cases that the test lacked; `55e7e38` adds them. The series ran
  again on the final scripts and tests: 42 caught, and one that changes nothing. Two
  controls that the list had left out were then removed too, each caught: 45 in all.
- Every earlier record is found again in the same runs, and G01, M08, R05, V04, B07,
  D08 and S08 pass on the real file, S08 at the distances of its own validation.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy with the version of the CI, both WASM32 targets, and the lists of paths of the
  workflows.

Where the record says less than one could read, it says so: the first full local run of
the Rust commands is on the code before its last two changes, and after them only what
they touch ran locally; the bound of a conversation is held as WASM32 alone, and a
conversation of that size is never cut into tokens; X10 holds which token is highest,
not a score; one branch of a script is reached by no case of its test; the times are one
run each on shared machines. The [limits](03-validation.md#limits-of-this-evidence) name what these runs do not show.

The owner's review of pull request 29 (#29) arrived while this record was written: four
remarks of the third priority, two on `conversation/write.rs` and two on the scripts of
the conversations. None is corrected here. They go to
`correction/tg-005-text/pr-29`, tests first, and this record will gain a section there.

Review of pull request 29 (#29), 2026-12-27, on the commit that adds this paragraph, on
top of `dd79aba`.

- The [section of the record](03-validation.md#review-of-pull-request-29) says what ran and what did not: the checks
  that the changes touch, once, as the owner asked; not the faults of the slice, and not
  the whole core locally as WASM32. The failures before the correction are local.
- X01 to X09 pass on x86-64, native ARM64, WASM32 and Rust 1.81 in [52090988857](https://github.com/jeremienunez/tacosGPU/actions/runs/52090988857) and
  [52090990961](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990961), both records of the conversations are written again by llama.cpp in
  [52090990972](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990972), and X10 passes on the real file on both architectures in [52090991023](https://github.com/jeremienunez/tacosGPU/actions/runs/52090991023),
  all on `dd79aba` and at the first attempt.
- The failure of the `wasm-test` job on `1503071`, in [52089781382](https://github.com/jeremienunez/tacosGPU/actions/runs/52089781382) and [52089928297](https://github.com/jeremienunez/tacosGPU/actions/runs/52089928297),
  stays recorded with its cause as far as it was found: Node.js 22 stops on any WASM
  program that holds a long text. The test that showed it is unchanged.
- The arm of `SizeOverflow` is held where a count is 32 bits, by the `wasm-test` job
  alone, and the longer marker on the small vocabulary alone: the record says so.
- The local figures were taken from the output of the commands, kept by the session that
  ran them; those of the runners were read in the log of each job.
