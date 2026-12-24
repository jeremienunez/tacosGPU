# TG-002 — run of the reference runtime: tokens and logits of the pinned model

## Requirements and baseline

S0 in the [PO](../../../docs/PO.md) asks to run llama.cpp on the frozen model.
ADR-005 names "golden logits with a fixed model" as the reference of the
engine, US-04 asks for "golden logits + tokens", and NFR-01 for documented
tolerances, the same first token outside near-ties, and no NaN or infinity.
The [BDD matrix](../../../docs/BDD.md) lists this as its third layer of proof:
pinned GGUF, tokenizer, reference runtime commit, tokens and logits.

Baseline `eb73e04`, `main` after [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5), green CI
([51472958985](https://github.com/jeremienunez/tacosGPU/actions/runs/51472958985), [51472959046](https://github.com/jeremienunez/tacosGPU/actions/runs/51472959046)). The model, the tokenizer and the
revision of llama.cpp are pinned in the [model page](../../../docs/MODEL.md). Until now only
the reader of llama.cpp was used: no text was cut into tokens and no logit
was computed by anything.

No scenario of the BDD registry is closed by this slice. Its outputs are the
inputs of TG-005 (tokenizer), TG-006 (reference generation) and scenario A01.

## Inputs

- [Model page](../../../docs/MODEL.md), [fetch_pinned_model.sh](../../../scripts/fetch_pinned_model.sh),
  [fetch_reference_reader.sh](../../../scripts/fetch_reference_reader.sh), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md).
- llama.cpp at `868803eb50d0c014f8c68a6ab94a877e90920416`, read on 2026-12-24:
  - `ggml/include/ggml.h` lists `GGML_TYPE_Q1_0 = 41`, and the processor
    backend has code for it on x86 and ARM: the runtime can run the pinned file.
  - `include/llama.h` is the public interface: tokenizing, evaluating a batch
    of tokens, reading the logits of a position.
  - `tools/tokenize` prints the token ids of a text. `examples/debug` saves
    the logits of the last token of a prompt. Both are upstream programs.
  - By default the runtime keeps attention keys and values as 16-bit floats
    and uses a fused attention on them (`src/llama-graph.cpp`). With that
    attention disabled and a 32-bit cache, every step is in 32-bit floats.
- The owner's VM has no system C++ compiler. With the owner's agreement, a
  compiler, CMake and Ninja were installed in the home directory, without
  administrator rights. The CI runners have their own.

## Scope

One vertical slice: llama.cpp, built from the pinned source, runs the pinned
model on prompts written in the repository, and what it computes is recorded
in a small text file that CI can reproduce.

1. A script fetches the whole source of llama.cpp at the pinned revision into
   a directory outside the repository and refuses a source that differs.
2. A folder `reference/` holds the build file and one small C++ program,
   `reference_run`. It calls the public interface only: cut a prompt into
   tokens, evaluate them, write the logits after every token, continue
   greedily for a fixed number of tokens. The build is the same on every
   machine of one architecture: processor only, no tuning for the build
   machine, no AVX-512, no outside thread library. The program asks for the
   32-bit path described above.
3. A file of fixed prompts: plain text in English and French, code, one single
   token, two conversations written with the model's markers, and texts that
   are only cut into tokens (spaces, other scripts, emoji, numbers, symbols,
   markers read as text and as special tokens).
4. A Python script runs the program on every prompt and writes, or checks,
   `reference_outputs.tsv`: the token ids of every prompt; for evaluated
   prompts the continuation and, after every token, a summary of the logits
   (highest values with their token ids, a regular sample, mean and
   deviation), and the SHA-256 of the full logits. A greedy choice is recorded
   only if it leads the runner-up clearly; otherwise the script refuses and
   the prompt must be changed.
5. The same script compares in two ways: line for line, for the build that
   wrote the file; within a written tolerance, with identical token ids, for
   another processor or compiler.
6. The program is checked against the two upstream programs: same token ids
   as `llama-tokenize` on every prompt, same logits as `llama-debug` on the
   last token of the plain prompts. The distance to the runtime's default
   settings (16-bit keys and values) is measured and written down.
7. A CI workflow builds and runs all this on Linux x86-64 and native ARM64.
8. [check_layout.py](../../../scripts/check_layout.py) counts C++ and CMake files as code.

## Expected tests

| Given | When | Then |
|---|---|---|
| The pinned source, fetched by the script | It is fetched again | Reused as is; an edited, deleted, added, ignored or staged file, a foreign folder or a place inside the repository is refused and left untouched |
| The pinned model and the fixed prompts | The reference program runs twice, with one thread and with two | The same lines, digests included |
| The recorded outputs | The x86-64 runner rebuilds and reruns | The same lines |
| The recorded outputs | The ARM64 runner rebuilds and reruns | The same token ids and continuations; logits within the tolerance; the measured distance is printed |
| Every prompt | `llama-tokenize` cuts it | The token ids of the reference program |
| Every plain evaluated prompt | `llama-debug` saves the logits of its last token, with the same 32-bit settings | The logits of the reference program for that position |
| A stand-in program instead of the runtime | Its logits move by less, then by more, than the tolerance; a token id changes; a row is missing; a greedy choice is a close race; a recorded value is edited | Accepted in the first case only; each refusal says why |
| A C++ file of 201 lines | `check_layout.py` runs | Refused |

## Out of scope and dependencies

- No code of the engine: `crates/` is unchanged. Nothing in Rust reads the
  recorded outputs yet; TG-005 and TG-006 will.
- Rendering the chat template: the two conversations are written by hand
  with the markers that the pinned template produces. A template engine is
  TG-005's question.
- Sampling other than greedy, long contexts, batches of several sequences.
- Speed of the reference runtime: nothing here is a benchmark.
- Memory accounting of a session, target-device metadata, device and browser
  baselines, the project licence: other boxes of TG-002.
- No weight, full logits file or credential enters Git. The prompts are
  written for the project and contain no personal text: the rule against
  committing prompts is about personal ones.
- New code respects the 200-line limit; test files are the allowed exception.

## Acceptance

- The source of the runtime is fetched and verified by a script with its
  own test, and the build leaves it untouched.
- The recorded outputs are reproduced line for line on x86-64 and within the
  written tolerance on native ARM64, in CI.
- The reference program agrees with the two upstream programs.
- The tolerance and the lead required of a greedy choice are justified by
  measured figures, written in the documentation with their date.
- Registry, oracle, ICM and layout checks pass; the Rust tests are unchanged.
- The status records say what the reference run covers and what stays open.
