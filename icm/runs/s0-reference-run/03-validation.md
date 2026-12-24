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

## Review fixes, `a40b123` to `2755e55`

Correction of [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7), proposed as [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8). All runs
are of 2026-12-24.

**Failure first.** On the scripts of `75c7984`, with the tests of `a40b123`,
on the owner's VM (Git 2.52.1). This evidence is local: the branch was pushed
with its fixes, so no CI run exists on the tests alone.

| Test | Result before the fixes |
|---|---|
| `test_reference_outputs.py` | failed: "('non-finite nan first', ['--write'], 0, 'Reference outputs written: 21 lines, 12 rows of logits.'". Case by case: 7 of the 9 non-finite rows were written into a reference, and `--check --exact` then reproduced each of the 7. The 2 others, a NaN and a +Inf on a row where a token is chosen, were refused for another reason |
| `test_fetch_reference_runtime.py` | failed: the 3 hidden changes were accepted with exit code 0 and the line "llama.cpp … is in …" |
| `test_fetch_reference_reader.py` | failed: an edit behind `assume-unchanged` and a deletion behind `skip-worktree` were accepted. An edit behind `skip-worktree` was already refused: in a partial checkout this Git drops the mark of a file that is present |
| `test_reference_upstream.py` | failed: with the text of a prompt changed under the same name, the validation passed on the kept run of the old text |

The same on real files, with the scripts of `75c7984` (of `main` for the
reader) and then the corrected ones:

| Case | Before | After |
|---|---|---|
| Real source of llama.cpp, `src/llama.cpp` edited behind `assume-unchanged` | accepted; `git status` prints nothing | refused, "h src/llama.cpp"; file and index unchanged |
| The same behind `skip-worktree` | accepted | refused, "S src/llama.cpp"; file and index unchanged |
| Real reader, `gguf-py/gguf/constants.py` edited behind `assume-unchanged` | accepted | refused, "h gguf-py/gguf/constants.py" |
| Real reader, `gguf-py/README.md` deleted behind `skip-worktree` | accepted | refused, "S gguf-py/README.md" |
| Kept run of the real model, text of the last prompt changed | "same token ids on 20 prompts", exit 0 | "end-of-text: stale prompt in kept directory", in 0.1 s, before any upstream program |

The copies were restored afterwards and both scripts accept them again.

**After the fixes**, at `2755e55`:

| Check | Result |
|---|---|
| `python3 scripts/tests/test_reference_outputs.py` | identical and near outputs accepted, 9 kinds of difference and 9 non-finite logits refused; locally and in [run 51560597383](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597383) on x86-64 and native ARM64 |
| `python3 scripts/tests/test_fetch_reference_runtime.py` | clean reuse accepted, 11 altered folders refused untouched; same run, both runners |
| `python3 scripts/tests/test_fetch_reference_reader.py` | clean reuse accepted, 10 altered folders refused untouched; same run, both runners |
| `python3 scripts/tests/test_reference_upstream.py` | a stale kept directory refused with the other cases; same run, both runners |
| "Core correctness" | [51560597383](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597383), push [51560589665](https://github.com/jeremienunez/tacosGPU/actions/runs/51560589665): four jobs passed |
| "Real model import" | [51560597394](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597394): passed on both runners. The corrected reader script accepts the real checkout before and after the real `pip install`; "Reference manifest reproduced: 348 lines identical."; `bdd_g01` fails without the file and passes on it |
| "Reference runtime" | [51560597442](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597442): passed on both runners. The corrected fetch script accepts the real source before and after the build. x86-64, Intel Xeon 6973P-C: "186 lines identical." ARM64, Neoverse-V3: same token ids, largest difference on a recorded logit 0.134, on a mean or a deviation 0.0193. Upstream programs agree |
| Local, real model, corrected scripts, program rebuilt | "Reference outputs reproduced: 186 lines identical."; upstream programs agree on 20 and 5 prompts |

Each fix was then weakened in a copy, and its test failed each time, eleven
times in all: NaN only, infinities only, the check moved after the summary;
marks compared without regard to case, only one of the two marks, for each
fetch script; no restriction to `gguf-py` for the reader, which then refuses
a clean checkout; no comparison of the kept text, or for the first prompt
only.

The Neoverse-V3 of this run computed the recorded prompts for the first
time: its largest difference is the 0.134 of the Neoverse-N2, at the same
place. The Xeon 6973P-C is the fifth x86-64 processor to give the same lines.

Not covered: a checkout whose own Git settings were altered so that Git no
longer compares files as usual. The fetch scripts rely on Git for the
comparison.

## Second correction

On 2026-12-24 [PR #7](https://github.com/jeremienunez/tacosGPU/pull/7) passed [core](https://github.com/jeremienunez/tacosGPU/actions/runs/51565865194),
[model import](https://github.com/jeremienunez/tacosGPU/actions/runs/51565865282) and [reference runtime](https://github.com/jeremienunez/tacosGPU/actions/runs/51565865346)
at `87111bf` after [PR #8](https://github.com/jeremienunez/tacosGPU/pull/8). Two cases still escaped those tests.

For [PR #9](https://github.com/jeremienunez/tacosGPU/pull/9), run the [script tests](02-implementation.md#tests-and-commands)
at [`f47bb57`](https://github.com/jeremienunez/tacosGPU/commit/f47bb5792e153b54033f75b514218e62e88cc47c) and [`789880d`](https://github.com/jeremienunez/tacosGPU/commit/789880d8832d4b7077403f10ff99834352e920df).
Both revisions were tested locally in isolation on Linux x86-64 with
Python 3.12.16, Git 2.47.3 and Bash 5.2.37.

| Case | Tests alone at `f47bb57` | With both fixes at `789880d` |
|---|---|---|
| Edit under `assume-unchanged`, grep exits 2 | Both fetchers accepted the edit | Both refused it, including when grep returned 127. Files and index stayed intact after [`7cffd9b`](https://github.com/jeremienunez/tacosGPU/commit/7cffd9bcf0f80702ade311f901d6aaa5605f1a7b) |
| Extend a retained UTF-8 prompt to 64 MiB under a 48 MiB address-space limit | `MemoryError` | Clean stale-prompt refusal before upstream programs ran. One extra byte was also rejected |

All six script suites passed locally after the fixes. The eight PR jobs
on `789880d` passed in [core](https://github.com/jeremienunez/tacosGPU/actions/runs/51601382860),
[model import](https://github.com/jeremienunez/tacosGPU/actions/runs/51601382977) and [reference runtime](https://github.com/jeremienunez/tacosGPU/actions/runs/51601383037).
x86-64 reproduced all 186 lines. Native ARM64 matched the token ids and
the maximum recorded logit difference was 0.134 across 148 rows.
The memory limit applies to the Python check alone.

## After the merge of the corrections, 2026-12-24

**On `87111bf`**, the merge of [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) into the feature branch. Its tree
is the one of `4ebadac`, the head that pull request 8 validated. Beside the
three workflows named above, on the owner's VM (x86-64, two cores at low
priority):

| Check | Result |
|---|---|
| `check_bdd.py`, `check_oracle.py`, `check_icm.py`, `check_layout.py` | passed |
| the six script tests | passed |
| `cargo test --workspace --locked --offline` | 1 + 17 + 9 tests and the doctest passed; `bdd_g01` ignored without the file |
| both fetch scripts on the real checkouts, after the build | accepted |
| `reference_run`, rebuilt from the merged source, on the real model, one thread | "Reference outputs reproduced: 186 lines identical."; same SHA-256 as the recorded file |
| the same against the ARM64 file of [run 51565865346](https://github.com/jeremienunez/tacosGPU/actions/runs/51565865346) | token ids identical; 0.134 at most on a logit, 0.0193 on a mean or a deviation |
| `reference_upstream.py` on the kept run | same token ids on 20 prompts; same logits, bit for bit, on 5; default settings 0.2129 away |

**On `032a7b8`**, the merge of [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) into the feature branch:
"Core correctness" [51604045130](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045130) and, for the push, [51604033754](https://github.com/jeremienunez/tacosGPU/actions/runs/51604033754),
"Real model import" [51604045156](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045156) and "Reference runtime"
[51604044999](https://github.com/jeremienunez/tacosGPU/actions/runs/51604044999) passed on both runners. x86-64, AMD EPYC 7763: 186 lines
identical. ARM64, Neoverse-N2: token ids identical, 0.134 at most on a logit,
0.0193 on a mean or a deviation. The manifest of 348 lines is reproduced and
G01 fails without the file and passes on it.

On the owner's VM, the repository checks, the six script tests, `cargo test`
and both fetch scripts passed on `032a7b8`. The local run of the real model
on that commit was stopped when the pull request was merged, and is not
claimed: the workflow above ran it on both architectures.

**On `main`**, `e032301`, the merge of [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) by the owner. Its tree
is the one of `032a7b8`. "Core correctness" [51605669397](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669397), "Real model
import" [51605669483](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669483) and "Reference runtime" [51605669358](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669358) passed
on both runners. x86-64, Intel Xeon 8370C: 186 lines identical. ARM64,
Neoverse-N2: within the tolerance, 0.134 at most.
