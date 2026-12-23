# TacosGPU — agent entry point

TacosGPU is a Rust-first, edge-first language model inference engine. The priority
is correctness, bounded memory and measured performance on small ARM devices and browsers.

## Before editing

1. Read [CONTEXT.md](CONTEXT.md) for routing and [TODO.md](TODO.md) for priorities.
2. Read the newest relevant entry in [CHANGELOG.md](CHANGELOG.md) for handoff.
3. Read [engineering rules](icm/_shared/engineering.md).
4. Read [ICM workflow](icm/CONTEXT.md) and [active work](icm/active.md).
5. Load only the relevant requirements, scenario, code and stage contract.
   The PO is authoritative for scope; Gherkin defines acceptance.

## Working rules

- Use the four ICM stages: scope → implementation → validation → delivery.
- Keep the dependency-free, allocation-conscious `no_std` core; correctness first.
- Do not silently mark unexecuted tests, unsupported targets or speedups as verified.
- Keep scenario IDs stable, tests deterministic and performance comparisons fair.
- Do not commit credentials, model weights, raw prompts or large run artifacts.
- Do not rewrite unrelated code or introduce dependencies without justification.

## Branches and correction cycle

Mandatory. [CONTRIBUTING.md](CONTRIBUTING.md) is the full text.

- A feature lives on `feature/<task-id>-<feature-name>`, for example
  `feature/tg-001-gguf-reader`. Never commit on `main`.
- Never push a correction to a feature branch that is under review. When a
  pull request is refused or its validations fail, create
  `correction/<task-id>-<feature-name>/pr-<id>` from the feature branch, for
  example `correction/tg-001-gguf-reader/pr-1`. Later rounds end in `-02`, `-03`.
- Order of work: regression tests that reproduce the problems, then the
  corrections, then a correction pull request that targets the feature branch.
  Once its tests and review are validated, merge it into the feature, run the
  validations of the initial pull request again, and merge the feature into
  `main` only after complete validation.
- One branch per logical scope of correction. Atomic Conventional Commits.
  No refactoring unrelated to the correction.
- Cross-reference pull requests and commits, and keep the history of
  validations and failures in the ICM records.

## File and folder layout

Mandatory. [CONTRIBUTING.md](CONTRIBUTING.md) is the full text.

- Name folders and files in plain words after what they hold, so that a reader
  who does not program can find their way: one subject per folder, one role
  per file.
- A code file holds at most 200 lines; very long test files are the only
  exception. Split a longer file by role into a folder named after its subject,
  and list its files in the folder's entry file.

## Mathematical and R&D reports

Prefer LaTeX with BibTeX for the full report and a linked Markdown synopsis for
GitHub. Use the [edge study](research/edge/paper/) as a working example. Include
a reproducible PDF build, source data for figures and tables, and primary sources.
Separate device measurements, numerical simulations, assumptions and limitations.
Keep the PDF as a build artifact and the editable sources in the repository.

## Before handing off

Run applicable checks in the stage contract. Record commands, results, environment
and limitations. If unavailable, state that explicitly and leave the gate open.
Update TODO, BDD status (if affected), and prepend a concise CHANGELOG entry.
Update the active run and its gate records. Leave the next agent one concrete next action.
