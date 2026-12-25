pass

Validation review, 2026-12-25.

`Core correctness` passed for `8d81e36` with its six jobs, on the push
([51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369)) and on the pull request ([51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727)), and `Real model import`
passed on both architectures ([51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743)). R01 to R04 pass on x86-64, on native
ARM64, as 32-bit WebAssembly under WASI and with Rust 1.81; R05 passes on the real
pinned file on x86-64 and on native ARM64, and fails without the file. On both Linux
runners the Python script writes both committed records again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and the tests count what they
  compared: 15 keys and 13 sorts of tensors for the pinned model, 310 tensors, 24 for
  the small one, 10 lines of each record, 14 swaps of two dimensions, 17 unread keys and
  17 unread tensors.
- R01 to R04 run in the default test run on the three architectures and with the
  minimum Rust version; R05 runs in the workflow of the real model.
- The script runs in CI on both Linux runners, under Python 3.12.3, and locally under
  3.9.25 and 3.12.16; its own test alters the manifest and the records.
- The [validation record](03-validation.md) holds the deliberate faults in the Rust code: 67, of which
  66 are caught on a 64-bit machine and the last one as 32-bit WebAssembly, where alone
  it can be seen.
- It holds the faults in the script, each part of each control removed alone: 53, of
  which 52 are caught and one changes nothing and is shown so.
- The words of the three slices of TG-004 and the figures of the memory plan did not
  change: 137, 268, 54 and 11 lines are found again by their scripts and by the Rust
  tests, and G01 and M08 pass on the real file.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Where the record says more than the scope asked, it says so: the accepted values at the
edges, compared between the two writings on 16 records; the one value that the script
refuses and the crate reads, with the limit that explains it. Where it says less, it
says so too: a first series of faults in the script that the tool got wrong is not
counted, and the [limits](03-validation.md#limits-of-this-evidence) name what these runs do not show.

Review of pull request 20, 2026-12-25, commit `1647433` of [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21).

"Core correctness" passed with its six jobs on the push ([51833421751](https://github.com/jeremienunez/tacosGPU/actions/runs/51833421751)) and on the
pull request ([51833426965](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426965)), and "Real model import" passed on both architectures
([51833426918](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426918)), as the three had on `036b5cc`, the tree of the local run, and
on `8bd2eb1`. The regression tests failed before the corrections, in runs
[51822607158](https://github.com/jeremienunez/tacosGPU/actions/runs/51822607158), [51822665402](https://github.com/jeremienunez/tacosGPU/actions/runs/51822665402) and [51826892860](https://github.com/jeremienunez/tacosGPU/actions/runs/51826892860).

- Each of the four points of the review was reproduced before it was corrected, and
  each correction is the one that the review writes.
- The counts of the review are found: of 216 models whose rows are whole blocks, 216
  are accepted; with one row off a multiple of 128, none was refused at `cc9b39f` and
  216 are.
- Both records did not change: 38 lines each, found again under Python 3.9.25 and
  3.12.16 and on both Linux runners. The 137, 268, 54 and 11 lines of the earlier
  slices are found again.
- 41 faults in the corrected scripts, each part of each new control removed or changed
  alone, make the test of the configuration script fail, and the four of the shared
  parser the test of the memory script too. Nine faults in the Rust code each make a
  scenario fail. The copies without a fault pass before and after.
- Of the 41 local commands, the Python ones under both Pythons, 40 passed on the tree
  of `036b5cc`; `git diff --check` stopped on a blank line at the end of a record that
  was being written, and passes since. `8bd2eb1` and `1647433` change one test alone,
  which passes under both Pythons on the last tree.
- The time of the search for an unread key is measured on one x86-64 virtual machine.
  Nothing is measured on an ARM device, and the record says so.
- Evidence and limits: [validation record](03-validation.md), section "Review of pull request 20".

Review of pull request 21 (#21), 2026-12-25, commit `04c00b7`.

"Core correctness" passed with its six jobs on the push ([51849991774](https://github.com/jeremienunez/tacosGPU/actions/runs/51849991774)) and on the
pull request ([51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450)), and "Real model import" passed on both architectures
([51849995443](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995443)). The regression test failed before the correction, in runs
[51849199203](https://github.com/jeremienunez/tacosGPU/actions/runs/51849199203) and [51849203331](https://github.com/jeremienunez/tacosGPU/actions/runs/51849203331).

- The defect of the review was reproduced before it was corrected: two versions of a
  manifest that are each refused alone gave the 38 lines of the small model when one
  replaced the other between the two readings.
- Both records did not change: 38 lines each, found again under Python 3.9.25 and
  3.12.16 and on both Linux runners. The 11 lines of the memory figures are found again.
- Four faults in the correction, each changed alone, make the test of the configuration
  script fail. The copy without a fault passes before and after.
- The whole list of local commands was not run again on this tree, and the record says
  so: it runs again on the feature branch after the merge.
- Evidence and limits: [validation record](03-validation.md), section "Review of pull request 21".
