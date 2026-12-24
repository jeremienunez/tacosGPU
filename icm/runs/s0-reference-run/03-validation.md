# TG-002 validation — run of the reference runtime

All runs are of 2026-12-24. The code validated is commit `294ee93` of branch
`feature/tg-002-reference-run`; the commit that adds this record changes
documents only.

## Local run

Machine: the owner's VM, Linux 6.12 x86-64, Intel Xeon Platinum 8167M, two
cores at low priority. Tools: Python 3.9.25, rustc and cargo 1.95.0, CMake
4.5.1, Ninja 1.13.2 and clang 22.1.8 (from zig 0.17.1), installed in the home
directory with the owner's agreement.

| Command | Result |
|---|---|
| `python3 scripts/check_bdd.py` | 27 mapped Rust tests, 12 future scenarios, 39 total |
| `python3 scripts/check_oracle.py` | three sections passed |
| `python3 scripts/check_layout.py` | 52 code files within 200 lines |
| `python3 scripts/tests/test_layout.py` | exit 0; it fails if `.cpp` or the `CMakeLists.txt` rule is taken out of the check |
| `python3 scripts/tests/test_fetch_reference_runtime.py` | clean reuse accepted; 8 altered folders, a foreign folder and a place inside the repository refused untouched |
| `python3 scripts/tests/test_reference_outputs.py` | identical and near outputs accepted, 9 kinds of difference refused |
| `python3 scripts/tests/test_reference_upstream.py` | agreeing programs accepted; other token ids, other logits and an uncheckable prompt refused |
| `python3 scripts/tests/test_fetch_pinned_model.py`, `test_fetch_reference_reader.py` | passed, unchanged |
| `cargo test --workspace --locked --offline` | 1 + 17 + 9 tests and the doctest passed; `bdd_g01` reported as ignored |
| `bash scripts/fetch_reference_runtime.sh <directory>` | 255 MB fetched; accepted again as is, also after the build |
| `cmake -S reference -B <build>` then build of `reference_run`, `llama-tokenize`, `llama-debug` | built |
| `reference_outputs.py <program> <model> --write <file> --keep <directory> --threads 2` | "Reference outputs written: 186 lines, 148 rows of logits." This file is the recorded one |
| the same with `--check fixtures/bonsai-1.7b/reference_outputs.tsv --exact --threads 1` | "Reference outputs reproduced: 186 lines identical." |
| the same with `--check` on the file computed by the ARM64 runner, without `--exact` | "token ids identical, 148 rows of logits within 0.5, their mean and deviation within 0.06. Largest difference on a recorded logit: 0.134 (chat, position 9); on a mean or a deviation: 0.0193. 0 of 8 prompts identical bit for bit." |
| `reference_upstream.py <build> <model> <directory>` | same token ids on 20 prompts; same logits, bit for bit, on the last token of 5 plain prompts; default settings 0.2129 away at most |

Not repeated locally, because no Rust file changed: the minimum Rust
version, Clippy, the release build and the two WASM32 targets. CI ran the
release build and the WASM32 targets, below.

## CI

On `294ee93`, all green on Linux x86-64 and native ARM64:

- "Core correctness": [51483339353](https://github.com/jeremienunez/tacosGPU/actions/runs/51483339353) and [51483346499](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346499). Registry, oracle, ICM and
  layout checks, the script tests, workspace tests, release build, benchmark
  smoke tests, WASM32 compilation and the WASM32 test run.
- "Real model import": [51483346603](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346603). G01 unchanged.
- "Reference runtime": [51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636).

What "Reference runtime" did on each runner: fetched the pinned model and the
pinned source, built the three programs with gcc 13.3.0, checked that the
build left the source untouched, ran the 20 prompts on four threads and
compared with the recorded file, ran them again on one thread and required
the same lines, then compared with the two upstream programs.

| Runner | Processor | Comparison with the recorded file | Upstream programs | Default settings |
|---|---|---|---|---|
| `ubuntu-24.04` | Intel Xeon Platinum 8370C | "186 lines identical." | agree | 0.2129 away |
| `ubuntu-24.04-arm` | Neoverse-N2 | "token ids identical, 148 rows of logits within 0.5, their mean and deviation within 0.06. Largest difference on a recorded logit: 0.134 (chat, position 9); on a mean or a deviation: 0.0193. 0 of 8 prompts identical bit for bit." | agree | 0.1828 away |

The run before, [51481443284](https://github.com/jeremienunez/tacosGPU/actions/runs/51481443284) on `279d003`, gave the same on an AMD EPYC 7763
and a Neoverse-N2. The files kept by the runners have the same SHA-256 in
both runs: `71b89b0b…` on x86-64, which is the recorded file, and `f5c397ff…`
on ARM64.

## Scope table

| Expected test | Evidence |
|---|---|
| Source fetched again, altered, foreign, inside the repository | `test_fetch_reference_runtime.py`, locally and in CI; real fetch reused before and after the build |
| Same lines with one thread and with more | CI, four then one, on both runners; VM, two then one |
| x86-64 runner reproduces the recorded lines | runs 51481443284 and 51483346636 |
| ARM64 runner: same token ids, logits within the tolerance, distance printed | same runs |
| `llama-tokenize` gives the same token ids on every prompt | same runs and VM |
| `llama-debug` gives the same logits on the last token of the plain evaluated prompts | same runs and VM, bit for bit |
| Stand-in: near, far, other token, missing row, close race, edited value | `test_reference_outputs.py` |
| C++ file of 201 lines refused | `test_layout.py` |

## Attempts that failed, and what changed

1. **A close choice.** The first full run on the VM stopped with "french,
   position 12: the greedy choice leads by 0.02042 only, under 0.1". Two
   prompts were replaced.
2. **Default settings.** A reading of the source showed that the runtime
   keeps attention keys and values as 16-bit floats by default. Measured
   against the 32-bit settings: 0.2129 on a last-token logit. The program
   was moved to the 32-bit settings before the first push.
3. **The tolerance was a guess.** Run [51478959782](https://github.com/jeremienunez/tacosGPU/actions/runs/51478959782) on `493a8a7` passed, but
   each runner only compared with itself then. The two files it kept were
   compared afterwards: same token ids and continuations, same first token on
   the 117 rows, and logits up to 0.148 apart, where the tolerance was 0.01
   and the smallest recorded lead 0.111. Had the file been recorded then, the
   ARM64 job would have failed. Commit `be5fe1f` sets the tolerance to 0.5
   and the lead to 1.0 and chooses the continuations again. In the recorded
   file the closest of the 35 choices leads by 1.64.
4. **One tolerance for everything.** With 0.5 on the mean and the deviation
   too, a stand-in whose logits all move by 0.2 was accepted. The test was
   written first and failed; commit `89fd33b` gives the mean and the
   deviation their own tolerance, 0.06, for a measured 0.0193.

## Findings

- The pinned runtime rounds activations to 8-bit integers before each
  product with a Q1_0 tensor, and its x86 and ARM versions of that rounding
  do not compute the scale alike. Its logits are therefore not those of an
  exact 32-bit product, and they differ between the two architectures. How
  much of the measured difference comes from that step was not isolated.
- On one architecture the numbers were identical on every machine tried:
  four x86-64 processors (Intel Xeon 8167M and 8370C, AMD EPYC 9V45 and 7763)
  with clang 22.1.8 and gcc 13.3.0; two ARM64 processors (Neoverse-V3 and
  Neoverse-N2) with gcc 13.3.0. The EPYC 9V45 and the Neoverse-V3 ran the
  earlier set of prompts: the comparison there is on that set for x86-64 and
  on the 75 rows shared by the two sets for ARM64.
- Between x86-64 and ARM64, on 3,543 recorded logits: half under 0.017, 90%
  under 0.048, 99% under 0.089, largest 0.134. The
  [reference page](../../../docs/REFERENCE.md) has the tables.

## Limitations

- Eight evaluated prompts, 34 tokens of context at most, greedy choice only,
  continuations of 1 to 8 tokens that stop before a close choice.
- The tolerant comparison accepts 0.5 on a logit: it tells a wrong
  computation from a right one, not a slightly inaccurate one from an exact
  one.
- The distance between an exact 32-bit product and the recorded logits is
  not measured. Nothing in Rust reads the recorded file.
- No speed, memory or device measurement. The durations seen are not a
  benchmark.
- macOS, Windows and other compilers were not tried.
