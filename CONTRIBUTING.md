# Contributing to TacosGPU

You can help by reporting a problem, clarifying a guide or changing code.
Read the [Code of Conduct](CODE_OF_CONDUCT.md) before participating.
The branch and review rules below apply to people and agents alike.
Agents start with [AGENTS.md](AGENTS.md).

## Report a problem or propose a change

[Search existing issues](https://github.com/jeremienunez/tacosGPU/issues)
for the symptom or idea. If you find a match, add any new evidence there.
Otherwise [open an issue](https://github.com/jeremienunez/tacosGPU/issues/new/choose).
A documentation fix can start with a link to the unclear passage and a
suggested replacement.

For a bug, share the smallest example that shows the difference between
the expected and actual results. Include the commit and the backend
(CPU, WASM or WebGPU). For a slowdown, compare the same device, model,
input, context and output length. Check that the generated tokens match.
Report time to first token separately from decode throughput. See the
[benchmark guide](docs/BENCHMARK.md) for units and measurement methods.

Issues are public. Use synthetic inputs and redact logs. Keep private
prompts, credentials, device identifiers and weights out of attachments.
For conduct concerns, follow the [reporting instructions](CODE_OF_CONDUCT.md#reporting-a-concern).

## Prepare a first pull request

1. Find the task ID in the [backlog](TODO.md). If the change has
   no task ID yet, an issue is a good place to agree on scope.
2. Fork the repository if you need write access. In your clone, start a
   [feature branch](#branch-names) from the current upstream `main`.
   For example, a TG-003 documentation change could use
   `git switch -c feature/tg-003-docs` from that revision.
3. Follow the [ICM stages](icm/CONTEXT.md) from scope through delivery.
   For a behavior change, update the [scenario and test mapping](docs/BDD.md).
   For a documentation change, check the links and commands you edited.
4. Push your branch and open a pull request against `main`. Include the
   task ID, related issue if any, what changed, the commands you ran and
   any checks still pending. If review or validation fails, follow the
   [correction cycle](#correction-cycle).

## Local checks

With Python 3 and Rust 1.81 or later, start in the repository root.
These checks run without downloading model weights.

```sh
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/check_dependencies.py
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
cargo test --workspace --locked --offline
git diff --check
```

The hosted checks call the scripts of [ci/](ci/README.md): each one runs on your machine too.

Use the [validation checklist](icm/03_validation/CONTEXT.md) and
[development guide](docs/DEVELOPMENT.md) for the full build, WebAssembly
targets and checks specific to your change. Record which devices and
backends you actually exercised.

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
