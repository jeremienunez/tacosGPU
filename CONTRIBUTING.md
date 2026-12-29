# Contributing — branches, correction cycle and file layout

These conventions are mandatory for every contributor, people and agents alike.
[AGENTS.md](AGENTS.md) is the entry point for agents. The
[ICM workflow](icm/CONTEXT.md) describes the four gated stages of a task.

## Branch names

| Purpose | Pattern | Example |
|---|---|---|
| A feature | `feature/<task-id>-<feature-name>` | `feature/tg-001-gguf-reader` |
| Correction of a pull request that was refused or whose validations failed | `correction/<task-id>-<feature-name>/pr-<id>` | `correction/tg-001-gguf-reader/pr-1` |
| Further corrections of the same pull request | `correction/<task-id>-<feature-name>/pr-<id>-02`, then `-03` | `correction/tg-001-gguf-reader/pr-1-02` |

- `<task-id>` is the backlog identifier in lower case, as in [TODO](TODO.md).
- `<id>` is the number of the feature's pull request.
- A correction branch is created from the feature branch it corrects.

## Correction cycle

Follow these steps whenever a pull request is refused or its validations fail.

1. Create the correction branch from the feature branch.
2. Add the regression tests that reproduce the reported problems.
3. Implement the corrections.
4. Open a correction pull request that targets the feature branch.
5. Validate its tests and its code review.
6. Merge the correction into the feature branch.
7. Run the validations of the initial pull request again.
8. Merge the feature into `main` only after complete validation.

## Engineering rules

- No direct commit on `main`.
- No correction pushed directly to a feature branch that is under review.
- One branch per logical scope of correction.
- Atomic commits that follow [Conventional Commits](https://www.conventionalcommits.org/).
- Single responsibility for functions and modules.
- Explicit and consistent naming.
- No refactoring unrelated to the correction.
- Update the [CHANGELOG](CHANGELOG.md), the [TODO](TODO.md) and the ICM records.
- Cross-reference pull requests and commits: a correction pull request names
  the feature pull request and the commits it corrects, and the changelog and
  the ICM record link both.
- Keep the history of validations and failures: a failed gate or CI run stays
  recorded next to the run that later passed.

## File and folder layout

- A reader who does not program must be able to find their way through the
  tree. A folder is named after one subject and a file after the one thing it
  holds, in plain words: `gguf/tensor.rs`, not `g_tns.rs` or `utils.rs`.
- A code file holds at most 200 lines. Very long test files are the only
  exception.
- A file that would pass the limit becomes a folder named after its subject,
  split by role. The entry file of that folder says in one line what each
  file holds.
- The limit covers code: Rust sources, scripts and workflows. Documents,
  records and data are not counted.
- `python3 scripts/check_layout.py` refuses a longer code file, and CI runs it.
- No other file is exempt. The code that predated the rule was brought under
  it in its own task, TG-003, never inside an unrelated correction.

## Licensing

TacosGPU uses the [MIT License](LICENSE). When introducing third-party
material, document the source, revision and license in the
[licensing guide](docs/LICENSING.md). Preserve its attribution and
update [third-party notices](THIRD_PARTY_NOTICES) when applicable.
Keep external model files, private text and credentials out of Git.
