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

## Tests and commands

```sh
python3 scripts/tests/test_fetch_reference_runtime.py
python3 scripts/tests/test_reference_outputs.py
python3 scripts/tests/test_reference_upstream.py
python3 scripts/tests/test_layout.py
python3 scripts/check_layout.py
python3 scripts/check_bdd.py
```

The commands that need the model and a compiler are on the
[reference page](../../../docs/REFERENCE.md), section "Run it".
