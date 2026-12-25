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
