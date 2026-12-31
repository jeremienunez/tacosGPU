# Reference run: tokens and logits of the pinned model

This page describes how llama.cpp computes and records scores for fixed
prompts on the [pinned model](MODEL.md). The [S12 comparison](LOGITS.md)
measures the engine against both these records and a scalar F32 oracle.

Two words used below. A *token* is a piece of text with a number; the model
reads and writes tokens. The *logits* are the scores that the model gives,
after reading a token, to every token of its vocabulary as a possible next
one: 151,669 numbers each time. The highest score is the model's first choice.

The original llama.cpp measurements date from 2026-12-24.

## The reference runtime

The reference is [llama.cpp](https://github.com/ggml-org/llama.cpp/tree/868803eb50d0c014f8c68a6ab94a877e90920416) at revision
`868803eb50d0c014f8c68a6ab94a877e90920416`, the revision already pinned for
the [reference reader](MODEL.md). It is under the MIT licence. That revision
runs the Q1_0 format of the model on a processor, x86 or ARM.

- [fetch_reference_runtime.sh](../scripts/fetch_reference_runtime.sh) fetches its whole source, 255 MB, into a
  directory outside the repository. A directory fetched earlier is reused
  only if every file is the pinned one and nothing else lies beside them. A
  file that Git was told to leave out of its comparisons (`assume-unchanged`,
  `skip-worktree`) is refused too: an edit behind such a mark would not show.
- [reference/CMakeLists.txt](../reference/CMakeLists.txt) builds it in another directory, so the source
  stays as fetched. The build is for the processor only and is the same on
  every machine of one architecture: on x86-64 it uses SSE4.2, AVX, AVX2, FMA,
  F16C and BMI2, never AVX-512; on ARM64 the `armv8-a` baseline. It does not
  tune itself to the machine that builds and uses no outside thread library.
- [reference_run.cpp](../reference/reference_run.cpp) is the only program of ours in the chain. It calls
  the public interface of llama.cpp: cut a prompt into tokens, evaluate them,
  write the logits after every token, then continue greedily, each time with
  the token of the highest logit. It is a measuring tool beside the engine and
  is never linked to it.

### 32-bit floats for the attention

By default llama.cpp keeps part of its work, the keys and values of the
attention, as 16-bit floats, and uses a fused attention on them. The
reference program turns both off, so that these steps are computed in 32-bit
floats: an engine that computes in 32-bit floats is then compared with the
same arithmetic there.

The difference is not small. On the last token of the five plain evaluated
prompts, the default settings move a logit by 0.21 at most on x86-64 and by 0.18 on
ARM64. A comparison with a default build of llama.cpp would
have to accept that much.

### The runtime rounds to 8 bits before each product with the weights

One step is not in 32-bit floats, and no setting changes it. Before each
product with a Q1_0 tensor, the pinned runtime rounds the values to multiply
to 8-bit integers, by groups of 32 values with one scale per group. In its
source, the product chosen for `GGML_TYPE_Q1_0` is `ggml_vec_dot_q1_0_q8_0`
([ggml-cpu.c](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/src/ggml-cpu/ggml-cpu.c#L231-L236)).

That rounding is written once per processor family, in
[arch/x86/quants.c](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/src/ggml-cpu/arch/x86/quants.c#L331-L333) and [arch/arm/quants.c](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/src/ggml-cpu/arch/arm/quants.c#L65-L66), and the two versions do
not compute the scale in the same way: x86 multiplies by 127 / max, ARM by
1 / (max / 127). A value that sits near a half can then be rounded up on one
and down on the other, and the result of the product moves by a whole step.

What was measured:

- **Two architectures do not give the same logits.** Between the x86-64 and
  the ARM64 build of the same source, on the same prompts, a recorded logit
  differs by up to 0.15. The token ids and every recorded choice are the
  same. The [measurements](#measured) below give the detail. How much of the
  difference comes from the rounding step was not isolated.
- **One architecture gives the same logits on every machine tried**, bit for
  bit: four x86-64 processors with two compilers, two ARM64 processors with
  one compiler.

And one consequence for the engine:

- **The rounded products change the scores.** [TG-006](LOGITS.md) measures
  the differences over two complete S12 sequences and sets the engine's
  thresholds against an independent scalar F32 oracle. The tolerances
  below apply only to comparisons between builds of llama.cpp.

## The prompts

[prompts.json](../fixtures/bonsai-1.7b/prompts.json) holds 20 prompts, written for this project.

| Prompts | Tokens | What is done |
|---|---|---|
| `capital`, `one-token`: a sentence to complete, and a prompt of a single token | 5, 1 | evaluated, continued for 1 token |
| `french`, `even-numbers`: two lists to continue | 11, 15 | evaluated, continued for 8 tokens |
| `code`: the start of a function | 8 | evaluated, continued for 3 tokens |
| `chat`, `chat-in-french`: one question each | 19, 22 | evaluated, continued for 5 and 7 tokens |
| `chat-with-system`: a system message, then a question | 33 | evaluated, continued until the model ends its answer, after 1 token |
| `spaces`, `scripts`, `emoji`, `numbers`, `symbols`, `address`, `repeats` | 11 to 59 | only cut into tokens |
| `markers-as-text`, `markers-as-tokens`: the same text read both ways | 15, 5 | only cut into tokens |
| `think-tags`, `tool-call`, `end-of-text`: other special tokens | 7, 14, 1 | only cut into tokens |

The three conversations are written by hand, with the markers that the pinned
[chat template](MODEL.md) produces for these messages, empty reasoning block
included. No template engine is involved. A later slice has llama.cpp run the
template on the same messages: the [records of the conversations](TEXT.md#where-the-expected-values-come-from)
are kept only if it then gives these tokens.

What the model adds, as text:

| Prompt | Added |
|---|---|
| `capital`, "The capital of France is" | ` Paris` |
| `french`, "Un, deux, trois, quatre, cinq," | ` six, sept, huit, ne` |
| `even-numbers`, "2, 4, 6, 8, 10," | ` 12, 14,` |
| `code`, "def add(a, b):" then "return" | ` a + b` |
| `one-token`, "Hello" | `:` |
| `chat`, "What is the capital of Italy?" | `The capital of Italy is` |
| `chat-in-french`, "Quelle est la capitale de la France ?" | `La capitale de la France est` |
| `chat-with-system`, one word asked, "What colour is the sky on a clear day?" | `Blue`, then the end token |

Each continuation stops before its first close choice, where two tokens are
nearly tied: see the next section.

## What is recorded

[reference_outputs.tsv](../fixtures/bonsai-1.7b/reference_outputs.tsv) has 186 lines of data: the token ids of the 20
prompts, the 8 continuations, and 148 rows of logits, one after every token
of the evaluated prompts and of their continuations.

A full row weighs 600 kB, so the file keeps a summary of each: the eight
highest logits with their token ids, the logit of every 10,000th token id,
the mean and the deviation of the row. It also keeps, for each prompt, the
SHA-256 of its full rows. The [fixture note](../fixtures/bonsai-1.7b/README.md) describes every field.

A row that holds a NaN or an infinity is refused before anything is written
or compared: no summary of such a row can enter the file.

A continuation is recorded only if each choice was clear: the chosen token
must lead the second one by 1.0 or more. Otherwise
[reference_outputs.py](../scripts/reference_outputs.py) refuses to write and the prompt has to be
changed or its continuation shortened. This applies to the 35 choices that
the runtime made: 34 added tokens and one decision to stop. In the recorded
file the closest of them leads by 1.64.

## Run it

Choose directories outside the repository. The model takes 248 MB, the
source 255 MB, the build about 1 GB.

```sh
bash scripts/fetch_pinned_model.sh /path/outside/bonsai
bash scripts/fetch_reference_runtime.sh /path/outside/llama
cmake -S reference -B /path/outside/build -DLLAMA_SOURCE=/path/outside/llama
cmake --build /path/outside/build --parallel 4 \
  --target reference_run reference_pieces reference_chat llama-tokenize llama-debug
python3 scripts/reference_outputs.py /path/outside/build/reference_run \
  /path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  --check fixtures/bonsai-1.7b/reference_outputs.tsv --keep /path/outside/kept
python3 scripts/reference_upstream.py /path/outside/build \
  /path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf /path/outside/kept
```

It needs CMake 3.22, a C++17 compiler and Python 3.9. `--keep` names a new
directory where the full rows of logits stay, 90 MB; without it they are
deleted. `reference_upstream.py` reads that directory and first requires the
text kept beside each run to be the text of the prompt today: a directory
kept before a change of `prompts.json` is refused. The scripts use four threads unless `--threads` says otherwise; the
number of threads changes the speed, not the result.

The [Reference runtime](../.github/workflows/reference.yml) workflow runs these steps on Linux x86-64 and
native ARM64. It starts [by hand](DEVELOPMENT.md#what-the-hosted-checks-run): it compiles
llama.cpp, downloads the model and computes with it each time, which a hosted
runner does slowly. The same workflow
writes the [records of the tokenizer](TOKENIZER.md#where-the-expected-values-come-from) again, with the same build:
`reference_pieces` is the second program of this repository that is built
with llama.cpp. `reference_chat` is the third: it writes the
[records of the conversations](TEXT.md#where-the-expected-values-come-from).

### A prompt past 2,048 tokens

The command line took at most 2,048 tokens of context for the 1.7B file before it read
the bound in the file. [One prompt](../crates/tacosgpu-cli/tests/long_context/prompts.json)
is longer, 2,593 tokens, and [its record](../crates/tacosgpu-cli/tests/long_context/reference.tsv)
holds what the runtime adds to it. The full record is 1.2 MB, a row for each position; the
repository keeps its lines but the rows before the last token of the prompt, which is all
that [the test](../crates/tacosgpu-cli/tests/dense_long_context.rs) reads. The `digest`
line still fingerprints every row of the run. On an x86-64 processor the test computes for more
than 26 minutes on one thread.

```bash
python3 scripts/reference_outputs.py /path/outside/build/reference_run \
  /path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  --prompts crates/tacosgpu-cli/tests/long_context/prompts.json --write /path/outside/long.tsv
awk -F'\t' '$1 == "tokens" { last = $4 - 1 } $1 != "row" || $3 >= last' /path/outside/long.tsv \
  > crates/tacosgpu-cli/tests/long_context/reference.tsv
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-cli --test dense_long_context -- --ignored
```

## How a fresh run is compared

`reference_outputs.py --check` compares in one of two ways.

- With `--exact`: the same lines, digests included. This is asked of the
  x86-64 runner of the workflow, because the file was written by an x86-64
  build.
- Without it: the same token ids for every prompt and every continuation;
  every recorded logit within 0.5; the mean and the deviation of every row
  within 0.06. The token of the highest logit must be the recorded one
  wherever the recorded first leads the second by more than 1.0. This is
  asked of the ARM64 runner.

The two figures come from the measurement, with a factor of about three: the
x86-64 and ARM64 builds differ by 0.15 at most on a recorded logit, and by
0.02 on a mean or a deviation. The lead of 1.0 is twice the tolerance: if
two computations are each within 0.5 of the recorded logits, and the
recorded first leads by more than 1.0, both make the same choice.

These tolerances serve this comparison only, the reference runtime with
itself between two architectures. They are not the thresholds of the engine.

A tolerance of 0.5 on a logit is wide: the logits of a row have a deviation
between 1.0 and 3.3 here. This comparison tells a wrong computation from a right one; it
does not tell an exact one from a slightly inaccurate one. Only the
comparison line for line does, and it holds on one architecture.

After a change of `prompts.json`, write the file again on an x86-64 machine
with `--write`, or take the one that the x86-64 runner of the workflow keeps
as `reference-outputs-ubuntu-24.04`, and commit it.

If one day the x86-64 runner stops giving the same lines without any change
in the repository, for instance after a new compiler on the runner, run the
comparison without `--exact`: it says whether the difference is one of
rounding. Then write the file again and record the reason.

## Measured

The recorded file was written on the owner's VM. The workflow then ran on
the recorded prompts in runs [51481443284](https://github.com/jeremienunez/tacosGPU/actions/runs/51481443284) and [51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636). An earlier run,
[51478959782](https://github.com/jeremienunez/tacosGPU/actions/runs/51478959782), used an earlier set of prompts, which shares 75 rows with this
one.

### The same numbers on one architecture

| Machine | Processor | Compiler | Result |
|---|---|---|---|
| Owner's VM, x86-64 | Intel Xeon Platinum 8167M | clang 22.1.8 | wrote the recorded file |
| GitHub runner, x86-64 | AMD EPYC 7763 | gcc 13.3.0 | the same 186 lines |
| GitHub runner, x86-64 | Intel Xeon Platinum 8370C | gcc 13.3.0 | the same 186 lines |
| GitHub runner, x86-64, earlier prompts | AMD EPYC 9V45 | gcc 13.3.0 | the same 149 lines as the VM on that set |
| GitHub runner, ARM64 | Neoverse-N2, two runs | gcc 13.3.0 | the same file both times |
| GitHub runner, ARM64, earlier prompts | Neoverse-V3 | gcc 13.3.0 | the 75 shared rows have the same summaries as on the Neoverse-N2; `french` and `chat-with-system`, unchanged between the two sets, have the same SHA-256 of their full rows |

### Between x86-64 and ARM64

The file computed by the ARM64 runner, compared with the recorded one:

| Compared | Result |
|---|---|
| Token ids of the 20 prompts and of the 8 continuations | identical |
| First token of each of the 148 rows | identical |
| Difference on a recorded logit, 3,543 values | half under 0.017; 90% under 0.048; 99% under 0.089; largest 0.134 (`chat`, position 9) |
| Difference on the mean of a row | 0.019 at most |
| Difference on the deviation of a row | 0.009 at most |
| Prompts whose full rows are identical | 0 of 8 |

On the earlier set of prompts, 117 rows, the largest difference on a
recorded logit was 0.148.

### Other checks, passed on both architectures

- A run on one thread gives the same lines as a run on four. On the VM: two
  threads, then one.
- `llama-tokenize`, the tokenizing program of llama.cpp, gives the same
  token ids on the 20 prompts.
- `llama-debug`, another program of llama.cpp, given the same 32-bit
  settings, gives the same logits bit for bit on the last token of the five
  plain evaluated prompts.
- With its default settings the same program is 0.2129 away at most on
  x86-64 and 0.1828 on ARM64.
- After the build, the fetch script still accepts the source: the build
  changed nothing in it.

For planning only, not a measurement of speed: on a runner the build takes
3 to 4 minutes and the 20 runs under half a minute; on two cores of the VM
at low priority, 14 minutes and about one minute.

## What this does not show

- Eight evaluated prompts and at most 34 tokens of context. Long contexts,
  where the position encoding matters most, are not covered.
- Close choices are left out on purpose. Where two tokens are nearly tied,
  the reference does not agree with itself between two processors, so
  nothing is recorded as "the" choice there.
- The recorded file keeps 24 logits out of 151,669 per row. A wrong value
  elsewhere, if it does not become the highest, is seen only by the mean, the
  deviation and the SHA-256, and the SHA-256 holds only on x86-64.
- The three conversations test the model on text shaped like the chat
  template. They do not test a template engine.
- Greedy choice only: no sampling.
- llama.cpp is another implementation, not a proof, and it rounds to 8 bits
  before its products with the weights. Agreement with it means that two
  programs compute nearly the same thing.
- The distance between an exact 32-bit computation and these logits is not
  measured.
- Nothing here measures speed or memory, of llama.cpp or of the engine.
- Nothing in Rust reads the recorded file yet.
