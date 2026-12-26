pass

Validation review, 2026-12-26.

`Core correctness` passed for `8410d36` with its six jobs, on the push
([52007046815](https://github.com/jeremienunez/tacosGPU/actions/runs/52007046815)) and on pull request 26 (#26) ([52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070)); `Real model import` passed
on both architectures ([52007053120](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053120)), and `Reference runtime` too ([52007053013](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053013)). D01 to D07,
D09 and D10 pass on x86-64, on native ARM64, as 32-bit WebAssembly under WASI and with
Rust 1.81, with the standard table and with the tiny one. D08 passes on the real pinned
file on x86-64 and on native ARM64, with each table, and fails without the file. D11
passes on the campaign on both, with each table, and fails without it. On both Linux
runners the four records are found again from llama.cpp, line for line.

Slice acceptance, against the [scope](01-scope.md) and its addition of 2026-12-26:

- Each scenario of the acceptance table has its test, and no expected value was written
  by the engine or computed by a script of this repository: the [validation record](03-validation.md#where-the-expected-values-come-from)
  names the program of llama.cpp behind each.
- Each criterion of the owner's study has its scenario: the classes of every character
  with each table (D03); French composed and decomposed, Arabic, Thai, Hindi, Chinese,
  Japanese, Korean, emojis, U+0085, U+FEFF, the line ends and several spaces in the 52
  texts (D09 for the pieces, D08 for the tokens); the bytes kept (D09, D11); no
  allocation (D10); both tables in every job; the benchmark on an ARM64 runner and as
  WASM. What is not there is said: no device of a user was measured.
- The scripts run in CI on both Linux runners, under Python 3.12.3, and locally under
  3.9.25 and 3.12.16.
- The record holds the deliberate faults in the Rust code: 136 with the standard table,
  135 caught by the usual run and one by D08 alone; 47 with the tiny table, each caught.
  Four passed a first series: two have their case, one was no fault, one is the fault
  that D08 alone sees.
- It holds the faults in the scripts: 115, each caught. 21 passed a first series; each
  has its case, or its control was simplified because it was equivalent.
- The lines of the configuration, of the weights, of the block and of the memory plan
  did not change: their scripts find them again in the same runs, and G01, M08, R05,
  V04 and B07 pass on the real file.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy with the version of the CI, both WASM32 targets.

Where the record says less than one could read, it says so: the local run of the
scripts is on the tree of `eade901`, after which no script changed; the series of
faults in the Rust code ran before the two last changes of code, a line of a test and an
attribute; the first run of the CI was red in its job `lint`, for a lint that the local
Clippy did not have; the speed is two runs of shared runners and one local run; six
measures were made once and are held by no test. The [limits](03-validation.md#limits-of-this-evidence) name what these runs do
not show.
