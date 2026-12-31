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
