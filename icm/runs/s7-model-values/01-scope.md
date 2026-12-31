# TG-013 — the command line reads the values of the model in its file

## Requirements and baseline

The owner decided on 2026-12-31 that the engine writes no value of a model. The caller chooses
the context, up to the length that the file of the model declares, and the engine takes that
length from the file that it loads, as it takes the other values. His reason is the measure: a
bound written in the engine caps the load that a GPU can be given, and a result taken under it
says little. The same day he asked for one spelling that gives any setting on the command line,
`--set NAME=VALUE`.

Until this slice the command of the 1.7B file refused a context above 2,048 tokens, a constant
of `crates/tacosgpu-cli/src/model.rs`, while its file declares 32,768
(`qwen3.context_length` in its [configuration](../../../fixtures/bonsai-1.7b/configuration.tsv)).
The hybrid files already took their bound from their directory.

The slice serves US-07 of the [PO](../../../docs/PO.md): memory is counted before it is taken, and a
context that it cannot hold is refused with its total.

- Baseline: `eee60f7`, the head of `feature/tg-013-competitor-baseline`.
- Branch: `feature/tg-013-model-values`, in a checkout of its own, local only.
- Scenarios: N05 to N08 of the [settings](../../../features/settings.feature), L18 and L19 of the
  [command line](../../../features/cli.feature).
- No measured target: the slice claims no speed and no size, so it names no leaf of the
  [tree of conjectures](../../../research/conjectures/README.md).

## Inputs

- `crates/tacosgpu-cli/src`: `arguments.rs`, `command.rs`, `model.rs`, `budget.rs`.
- The table of settings of the core and its `Limits`, under which a request is resolved.
- [The commands of the 1.7B recorded before](../../../fixtures/hybrid/dense_commands.tsv), with the
  program built from the commit before the command line changed.
- The pinned 1.7B file and the four hybrid files, outside the repository.
- The [reference runtime](../../../docs/REFERENCE.md), llama.cpp at its pinned revision.

## Scope

1. The high bound of `--context` for the 1.7B file is the length that its directory declares.
   The constant of 2,048 goes.
2. `--set NAME=VALUE` gives any setting of the table. No option is removed or renamed.
3. The [literals check](../../../scripts/check_literals.py) watches the files of the command of the
   1.7B that this slice touches.

## Expected behavior

- A context from 1 to the declared length is accepted by the arguments. Whether the machine
  holds it is the answer of the memory plan, before any allocation.
- One more than the declared length is refused by the name of the setting, with that length.
- Every other command of the 1.7B gives the bytes and the exit code that it gave before.
- A prompt longer than 2,048 tokens gives the tokens that llama.cpp gives on the same file
  (L19, to be proven on a GPU path: see the acceptance).
- A setting given by `--set` has the effect and the trace of its option.

## Failure cases

- `--set` with no value, an unknown name, a value of another type, a setting given twice or
  by both spellings: refused before the model is opened, with the name of the setting.
- A refusal never quotes what was written: an unknown name is refused under `--set` itself.
- A file whose directory cannot be read cannot say its bound: it is refused where it was
  before, when the plan or the generation opens it, with the same message and code.

## Out of scope

- The web module, which still fixes its context at 512 tokens: the next slice of this run.
- The WebGPU and the native GPU paths.
- Any file other than the admitted ones: the list, the sizes and the SHA-256 do not change.
- The workload bounds of the benchmark programs, which are choices of a harness.

## Acceptance

- N05 to N08 and L18 each have one test, seen failing on the code of the baseline.
- L19 is stated and stays `@planned`. By the owner's word of 2026-12-31 a context that long is
  not computed on a processor alone: its proof waits for a GPU path. This slice records the
  reference that the proof will be held to.
- The recorded commands of the 1.7B replay byte for byte on the pinned file.
- `python3 scripts/check_literals.py` passes with the new files watched.
- The checks of the hosted workflow pass locally; the hosted runners and an ARM64 build
  are part of the validation, and stay open while the branch is local.

## Dependencies

The settings table and the hybrid command line of `feature/tg-013-hybrid-engine`, which the
baseline holds. The pinned files and the reference runtime are fetched outside the repository.

## The web module

The second slice of this run. Pull request 72 delivered the first one to `main` at `495a934`.

### Requirements and baseline

The same decision, for the browser. Until this slice `loadBonsai` took no context. The module
held 512 tokens, added 128 at most, took 65,536 bytes for a request and 80 messages for a
conversation, and its build capped its linear memory at 512 MiB. The file declares 32,768.

On 2026-12-31, during the slice, the owner said it again: no restriction on the side of the
context. The first version of the slice had removed the constants 512 and 128 and kept the
three other bounds; the scope below holds his word in full.

The same day, once pull request 73 was open, he refused the two defaults that the slice had
named in the web crate, 512 tokens and a quota of 128: no value is written anywhere, and a
default belongs to a configuration of the command line. The scope below holds that word too.
The table of the settings already said it: `context` and `max-new-tokens` are required there.

- Baseline: `495a934`, `main` after pull request 72.
- Branch: `feature/tg-013-web-context`, pull request 73. Its correction:
  `correction/tg-013-web-context/pr-73`, from `4826abd`.
- Scenarios: W94 to W96 of the [worker](../../../features/worker.feature), new; W06, W09 and N08
  reworded.
- No measured target: the slice claims no speed.

### Scope

1. `loadBonsai(file, { context })` takes the context when the module is created: any length
   from 1 to the one that the file declares. The page gives it; the module writes no default.
2. A generation has the context for its only bound. The page gives `maxNewTokens` with each
   request; the module writes no quota.
3. Nothing of ours bounds the context: the build writes no ceiling on the memory of the
   module, and a request has no count of bytes nor of messages. What a request may send
   follows from the context, as on the command line.
4. The WebGPU variant refuses any context but the one of its kernels, with its reason.
5. The entry `tacosgpu-web` of the bench gives the context of the point to the module.
6. The literals check watches the processor path of the web crate.

### Expected behavior

- Created at the first context that the table of the settings offers, the module gives the
  outputs that it gave.
- A larger context takes a prompt and a quota that the first refused, and gives the tokens
  of the command line.
- No default is written, in the engine or in the page. The site and the standalone page give
  their own context and quota, as any caller.

### Failure cases

- No context at creation: `InvalidContext`, by the name of the setting, before a worker is
  created or a file fetched. No quota in a request: `InvalidPrompt`, by the name
  `maxNewTokens`, before the worker is asked.
- A context outside the file: `InvalidContext`. A context whose rows the machine cannot hold:
  `InsufficientMemory`. Both name the setting, and no smaller context is taken.
- On WebGPU, another context than the one of the kernels: `UnsupportedContext`, by the name
  of the setting. Neither the processor nor another context stands in. That refusal comes
  before every reason to fall back: when the device cannot serve, without JSPI or without
  its files, the processor takes its place at the context of the kernels only.
- A request whose tokens and quota do not fit the context: `InvalidPrompt`, and the module
  stays usable.

### Out of scope

- The plan of the WebGPU variant computed from the file: the GPU nodes that follow.
- Rows in several pieces, a lighter cache or a 64-bit module, which would pass the 2 GiB of
  one row in 32-bit WebAssembly.
- What the standalone page and the site ask: each gives 512 tokens and a quota of 128, as
  before, in its own settings.
- A default configuration of the command line, where the owner wants the defaults to live:
  `--context` and `--max-new-tokens` are required there today. A later slice.
- A phone.

### Acceptance

- W94 to W96 each have one Rust test, seen failing on the baseline. The reworded W06 and W09
  are seen failing on the code that still held the bounds.
- The existing web tests give the same outputs at a context of 512 that they give, scalar
  and SIMD. Without a context nothing is created, and without a quota nothing is computed.
- In Chrome, on the pinned file: a larger context takes a prompt past 512 tokens and past
  65,536 bytes with the tokens of the command line; contexts that the ceiling of before
  refused are created; the length of the file is refused by the memory, by the name of the
  setting; the WebGPU variant refuses another context and nothing stands in.
- Asked by name without JSPI, then without the files of the device, the WebGPU variant
  refuses another context and falls back at the one of its kernels: Node tests, seen
  failing on the code of the first correction, and the same two cases in Chrome.
- The short trial of the bench passes on the desk computer, WebGPU and WASM.
- The checks of the hosted workflow pass locally, and on the hosted runners once the
  branch is pushed.
