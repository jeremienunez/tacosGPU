pass

Validation review, 2026-12-26.

`Core correctness` passed for `78eecb4` with its six jobs, on the push
([51868781586](https://github.com/jeremienunez/tacosGPU/actions/runs/51868781586)) and on pull request 22 (#22) ([51868867030](https://github.com/jeremienunez/tacosGPU/actions/runs/51868867030)), and `Real model import`
passed on both architectures ([51868866991](https://github.com/jeremienunez/tacosGPU/actions/runs/51868866991)). V01 to V03 pass on x86-64, on native
ARM64, as 32-bit WebAssembly under WASI and with Rust 1.81; V04 passes on the real
pinned file on x86-64 and on native ARM64, and fails without the file. On both Linux
runners the Python script writes the committed record again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and the tests count what they
  compared: 24 views, 15 tables and 9 gains, for the small model; 310, 197 and 113 for
  the pinned one, with its 242,357,152 bytes, 13,436,752 scales and 123,904 gains.
- V01 to V03 run in the default test run on the three architectures and with the
  minimum Rust version; V04 runs in the workflow of the real model.
- The script runs in CI on both Linux runners, under Python 3.12.3, and locally under
  3.9.25 and 3.12.16; its own test alters the file, the manifest and the record, and
  each file is opened once.
- The [validation record](03-validation.md) holds the deliberate faults in the Rust code: 39 on the
  final tree, each caught. The first series found two controls that no file could
  reach; one was removed and the other has a test of its own.
- It holds the faults in the script, each part of each control removed alone: 42, each
  caught.
- The lines of the configuration, the words of the three slices of TG-004 and the
  figures of the memory plan did not change: 38, 38, 137, 268, 54 and 11 lines are found
  again by their scripts and by the Rust tests, and G01, M08 and R05 pass on the real
  file.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Where the record says more than the scope asked, it says so: the values at the edges on
both sides, and one measure of time, given as one run on one machine. Where it says
less, it says so too: the local run of 52 commands is on the tree of `f374b3a`, and the
Rust commands alone were run again after the two commits that change Rust code; the
series of faults in the script ran under one Python; the [limits](03-validation.md#limits-of-this-evidence) name what these
runs do not show.

Review of pull request 22 (#22), 2026-12-26.

`Core correctness` passed for `7c4ee4b` with its six jobs, on the push
([51937247977](https://github.com/jeremienunez/tacosGPU/actions/runs/51937247977)) and on pull request 23 (#23) ([51937254079](https://github.com/jeremienunez/tacosGPU/actions/runs/51937254079)). The tests of the review,
pushed alone, failed first with 9 problems on both runners ([51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578)).

- The defect was reproduced before the correction as the review gives it: the manifest
  of the pinned model with 48 MiB, `MemoryError`, under both local Pythons.
- Each thing that the review asks to test has its cases, and they pass under Python
  3.9.25, 3.12.16 and, in CI, 3.12.3 on x86-64 and ARM64: the small model accepted, the
  pinned one refused in words before its file is started, the ceiling at its bounds on
  both sides, no record written or overwritten.
- The [section of the review](03-validation.md#review-of-pull-request-22-e351646-to-7c4ee4b) holds 17 deliberate faults in the corrected script,
  each caught, the clean copy passing before and after. One fault was added because an
  earlier case already refused the one before it.
- The record of the small model is found again, 60 lines. No Rust code, scenario,
  workflow or fixture changed; the checks of the repository are green.

Where the record says less than one could wish, it says so: the ceiling is not a
promise of memory, and the measures show an accepted model that does not fit in 48 MiB
under one of the two Pythons; the faults ran under one Python; the Rust commands were
run by CI alone, since no Rust code changed.

Review of pull request 23 (#23), 2026-12-26.

`Core correctness` passed for `6c25fec` with its six jobs, on the push
([51942567934](https://github.com/jeremienunez/tacosGPU/actions/runs/51942567934)) and on pull request 23 ([51942572420](https://github.com/jeremienunez/tacosGPU/actions/runs/51942572420)).

- The case that the review writes is in the test as written, and the test passes under
  Python 3.9.25, 3.12.16 and, in CI, 3.12.3 on x86-64 and ARM64.
- [Two faults](03-validation.md#review-of-pull-request-23-8b13c68-to-6c25fec) show what it holds: a refused check that empties its record is
  reported by the case of the review, alone for one of them, and the committed record
  is no longer given to a script that could write it.
- The count of tokens that the review corrects was found again by hand for both widths.

The width of 128 is not a case of the test, and the record says so.
