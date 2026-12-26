pass

Validation review, 2026-12-26.

`Core correctness` passed for `98d2b5a` with its six jobs, on the push
([51967101021](https://github.com/jeremienunez/tacosGPU/actions/runs/51967101021)) and on pull request 24 (#24) ([51967105351](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105351)), and `Real model import`
passed on both architectures ([51967105333](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105333)). B01 to B06 pass on x86-64, on native
ARM64, as 32-bit WebAssembly under WASI and with Rust 1.81; B07 passes on the real
pinned file on x86-64 and on native ARM64, with the same distances to the last digit,
and fails without the file. On both Linux runners the Python script writes the
committed record again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and the record of the block says
  what was compared: 15 products and 5 written rows (B01), 18 fingerprints of six steps
  and 6 of two tokens at an edge (B03), 20 scores (B06), three lengths of the working
  row (B05). B02, B04 and B06 hold each refusal alone and in its order, the bad value
  late.
- B01 to B06 run in the default test run on the three architectures and with the
  minimum Rust version; B07 runs in the workflow of the real model.
- The script runs in CI on both Linux runners, under Python 3.12.3, and locally under
  3.9.25 and 3.12.16. Its own test alters each line of the record, puts a wrong value in
  the new mirror and in each step of a block, gives the exact check of the product wrong
  words late in a table, and holds the new check against the one on fractions, on 779
  sums and 209 more that leave the range. It gives the script the manifest of the pinned
  model with 48 MiB: refused in words, nothing written. The record is opened once, which
  the test counts. The script takes no manifest from its command line, which the test
  holds; it reads the committed one through `small_model` of the script of the weights,
  called once, whose one opening the test of the weights counts.
- The [validation record](03-validation.md) holds the deliberate faults in the Rust code: 101, each
  caught by a scenario. Two passed a first series, and the record of the block gained
  two written rows and a line of scores for them.
- It holds the faults in the second writing, each part of each control removed alone:
  97, each caught, and 31 in the script of the reference values. Eight and two passed a
  first run; each has its case.
- Q11 to Q14, the lines of the configuration and of the weights, the words of the three
  slices of TG-004 and the figures of the memory plan did not change: 38, 38, 60, 137,
  268, 54 and 11 lines are found again by their scripts and by the Rust tests, and G01,
  M08, R05 and V04 pass on the real file.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Where the record says more than the scope asked, it says so: B07 on the real file, with
the faults that it sees and the nine that it cannot see; the values at the edges; the
measures of time, given as one run on one machine. Where it says less, it says so too:
the local run of 65 commands is on the tree of `e8cf594`, and the test of the script
alone was run again after the commit that changes it; most faults ran on earlier trees,
whose sources did not change and whose tests only gained cases; the faults in the
scripts ran under one Python; the 28 blocks of the real file were looked at once, by a
program that is not in the repository. The [limits](03-validation.md#limits-of-this-evidence) name what these runs do not
show.

Review of pull request 24 (#24), 2026-12-26, on the commit that adds this paragraph, on
top of `5151e47`.

- The [section of the record](03-validation.md#review-of-pull-request-24-ce4910c-to-5151e47) says what ran and what did not: the commands that
  the changes touch, once; not the 65 commands nor the 229 faults of the slice, on the
  owner's word. The failures before the correction are local.
- B01 to B06 pass on x86-64, native ARM64, WASM32 and Rust 1.81 in [51975294800](https://github.com/jeremienunez/tacosGPU/actions/runs/51975294800) and
  [51975381401](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381401), and B07 on the real file on both architectures in [51975381420](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381420), all on
  `5151e47`.
- The engine and the script give the same fingerprint for the token alone; the engine
  gave it while the record held no such line.
- No figure is stated that no command printed: 38 lines, 29 sums, 28 paths, 58 altered
  workflows, 198 lines.
