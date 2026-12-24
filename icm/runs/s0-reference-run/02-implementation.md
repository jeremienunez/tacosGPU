# TG-002 implementation — run of the reference runtime

Branch `feature/tg-002-reference-run`, cut from `main` at `eb73e04`.

## Changed

- [fetch_reference_runtime.sh](../../../scripts/fetch_reference_runtime.sh): fetches the whole source of
  llama.cpp at the pinned revision into a directory outside the repository.
  A directory fetched earlier is reused only if every file is the pinned one
  and nothing else, ignored files included, lies beside them.
- [reference/](../../../reference/): the build file and one C++ program, `reference_run`,
  179 lines. It calls the public interface of llama.cpp only.
- [prompts.json](../../../fixtures/bonsai-1.7b/prompts.json): 20 prompts written for the project, 8 of them
  evaluated and continued.
- [reference_outputs.py](../../../scripts/reference_outputs.py), with [reference_rows.py](../../../scripts/reference_rows.py) and
  [reference_compare.py](../../../scripts/reference_compare.py): run the program on every prompt, then write
  or compare the recorded file.
- [reference_outputs.tsv](../../../fixtures/bonsai-1.7b/reference_outputs.tsv): 186 lines of data and 71,166 bytes, with
  its [description](../../../fixtures/bonsai-1.7b/README.md). It holds token ids and summaries of
  logits, no weights and no full row.
- [reference_upstream.py](../../../scripts/reference_upstream.py): compares the program with `llama-tokenize`
  and `llama-debug`, two programs of llama.cpp itself.
- Tests without model or compiler: [test_fetch_reference_runtime.py](../../../scripts/tests/test_fetch_reference_runtime.py),
  [test_reference_outputs.py](../../../scripts/tests/test_reference_outputs.py), [test_reference_upstream.py](../../../scripts/tests/test_reference_upstream.py), with
  [stand_in_runtime.py](../../../scripts/tests/stand_in_runtime.py) in the place of the three programs.
- [reference.yml](../../../.github/workflows/reference.yml): workflow "Reference runtime" on Linux x86-64 and
  native ARM64. [ci.yml](../../../.github/workflows/ci.yml) runs the three new tests.
- [check_layout.py](../../../scripts/check_layout.py) counts `.cpp`, `.h`, `.cmake` and `CMakeLists.txt` as
  code; `.gitignore` refuses `*.logits`.
- [Reference page](../../../docs/REFERENCE.md), and the status documents: README, context
  map, model page, development notes, BDD matrix, TODO and changelog.

No file under `crates/` differs from `main`.

## Design

- **One build per architecture.** The build file turns off everything that
  depends on the machine that builds: no tuning to the local processor, a
  fixed list of instruction sets on x86-64 (no AVX-512), the `armv8-a`
  baseline on ARM64, no OpenMP, no compiler cache, static libraries. The
  source is added from outside and built in another directory; the workflow
  runs the fetch script again after the build to show that the source is
  still the pinned one.
- **32-bit floats for the attention.** `reference_run` disables the fused
  attention and asks for 32-bit keys and values. The default settings keep
  them as 16-bit floats.
- **What a line holds.** Token ids in full. For a row of 151,669 logits: the
  eight highest with their token ids, one logit every 10,000 token ids, the
  mean and the deviation, each with nine significant digits, which give back
  the same 32-bit float. For each prompt, the SHA-256 of its full rows.
- **Clear choices only.** The driver checks that each token the program added,
  and its decision to stop, is the highest logit of the row before it, and
  that it leads the second by 1.0 or more. Otherwise nothing is written.
- **Two comparisons.** The same lines, for the architecture that wrote the
  file. Or the same token ids, every recorded logit within 0.5, the mean and
  the deviation of every row within 0.06, and the same first token wherever
  the recorded lead exceeds 1.0.
- **Checked against upstream programs.** `llama-tokenize` must give the token
  ids of `reference_run` on every prompt. `llama-debug`, with the same 32-bit
  settings, must give the same logits bit for bit on the last token of the
  plain evaluated prompts. Each call writes into a new temporary folder, so
  a stale file cannot be read as a result.
- **Tests without the runtime.** A stand-in plays the three programs and can
  be asked to misbehave: other token ids, logits moved up and down or all the
  same way, a missing row, a crash, a close race, a wrong end token, a spike
  on another token.
- **Workflow cost.** The workflow compiles llama.cpp and downloads the model,
  so it starts only when the reference program, the prompts, the recorded
  file, the scripts or the workflow change, and on manual request.

## Deviations and decisions open to the owner

- The tolerance changed during the work. The first version accepted 0.01 on
  a logit and required a lead of 0.1, figures chosen before any measurement
  on another architecture. The first run of the workflow showed 0.148 between
  x86-64 and ARM64. The figures are now 0.5 and 1.0, and the prompts were
  chosen again so that every recorded choice is clear. The
  [validation record](03-validation.md) keeps that history.
- A second tolerance, 0.06 on the mean and the deviation of a row, was added
  after a review of the first: it is not in the scope.
- Continuations are short, 1 to 8 tokens: each stops before its first close
  choice. Longer continuations would need the reference to agree with itself
  between architectures on close choices, and it does not.
- The scope's test "one thread and two" is run as four threads then one in
  CI, and as two then one on the owner's VM.
- The recorded file was written on the owner's VM, an x86-64 machine, not by
  a runner. The x86-64 runner must reproduce it line for line.
- From the scope gate, still open to the owner: a C++ program in the
  repository; the 32-bit path as the reference; summaries instead of full
  rows; no cache of compiled files in CI; no scenario added to the registry.

## Review follow-up

The owner's review of [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) at `75c7984`, given on 2026-12-24,
asked for three corrections and made three remarks. They are made on
`correction/tg-002-reference-run/pr-7`, cut from the feature at `75c7984` and
proposed as [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8).

1. **P1, non-finite logits** (`9889747`). [reference_outputs.py](../../../scripts/reference_outputs.py)
   computed the summary of a row without looking at its values: a NaN or an
   infinity could be written into a reference and reproduced by
   `--check --exact`. Every row must now be finite before its summary is
   computed, on `--write` and on both kinds of `--check`. Fix `95cc2b9`.
2. **P2, source changes hidden from Git** (`0f50bf1`). [fetch_reference_runtime.sh](../../../scripts/fetch_reference_runtime.sh)
   trusted `git status`, which leaves out a file marked `assume-unchanged`
   or `skip-worktree`. The script now reads `git ls-files -v` and refuses any
   file whose mark is not the plain one; the status check stays. Fix `07871fc`.
3. **P2, stale kept directory** (`37b7c47`). [reference_upstream.py](../../../scripts/reference_upstream.py) took the
   prompt text from the kept directory and never compared it with the prompt
   file. The text kept beside each run must now equal the text of the prompt,
   for every prompt, before any upstream program is called. Fix `f4b939b`.

Remarks:

- The comment "Every step in 32-bit floats" in [reference_run.cpp](../../../reference/reference_run.cpp)
  contradicted the reference page. It now says that the attention is in
  32-bit floats and that the runtime still rounds to 8 bits before its
  products with Q1_0 weights. Commit `2755e55`.
- The tolerances 0.5 and 0.06 are kept, for the comparison of the reference
  runtime between architectures only. This is now written in
  [reference_rows.py](../../../scripts/reference_rows.py), on the reference page and in the fixture note.
- The thresholds of the engine are to be defined apart, in TG-006, against
  an independent scalar F32 oracle: written in the [TODO](../../../TODO.md) under TG-006.

Regression tests were written first, in `a40b123`:

- [test_reference_outputs.py](../../../scripts/tests/test_reference_outputs.py): the stand-in puts a NaN, a +Inf or a
  -Inf in the row after the first token, in a middle row or in the last
  row. The nine cases must be refused with "non-finite logits" on `--write`,
  `--check` and `--check --exact`, and no file may be written.
- [test_fetch_reference_runtime.py](../../../scripts/tests/test_fetch_reference_runtime.py): three more altered folders, a source
  file edited behind each of the two marks and one deleted behind
  `skip-worktree`. Each case first checks that `git status` sees nothing.
  The refusal must name the file and leave files and index as found.
- [test_reference_upstream.py](../../../scripts/tests/test_reference_upstream.py): the text of the first prompt, then of
  the last, changes under the same name. Each must be refused as stale,
  with no upstream program called, even one that would fail.

Beyond the review, one more defect of the same kind:

- [fetch_reference_reader.sh](../../../scripts/fetch_reference_reader.sh), the twin script merged with pull request 5,
  had the defect of point 2. It was reproduced first
  ([test_fetch_reference_reader.py](../../../scripts/tests/test_fetch_reference_reader.py), three more folders) and fixed the
  same way, for `gguf-py` only: in that partial checkout the files outside
  `gguf-py` are legitimately marked as left out. Fix `1b803e3`, in its own
  commit so that the owner can refuse it apart.

Known limit, not addressed: both fetch scripts still rely on Git to compare
files. A checkout whose own Git settings were altered is outside what they
verify.

## Second correction

[PR #9](https://github.com/jeremienunez/tacosGPU/pull/9) starts from `87111bf`, the merge of #8 into #7.
Tests in `f47bb57` reproduce both defects before the fixes.

- `7cffd9b` follows `07871fc` and `1b803e3`. Both fetchers stream the list
  into grep. Only grep can return 1 for no matches without an error.
  Bash `pipefail` propagates a failed Git listing even if the filter succeeds.
  The reader still limits the check to `gguf-py`.
- `789880d` follows `f4b939b`. The upstream check requests one byte beyond
  the expected UTF-8 length so a matching prefix with trailing data fails
  before the first upstream call. The bound depends on the current prompt.

## Tests and commands

```sh
python3 scripts/tests/test_fetch_reference_reader.py
python3 scripts/tests/test_fetch_reference_runtime.py
python3 scripts/tests/test_reference_outputs.py
python3 scripts/tests/test_reference_upstream.py
python3 scripts/tests/test_layout.py
python3 scripts/check_layout.py
python3 scripts/check_bdd.py
```

The commands that need the model and a compiler are on the
[reference page](../../../docs/REFERENCE.md), section "Run it".
