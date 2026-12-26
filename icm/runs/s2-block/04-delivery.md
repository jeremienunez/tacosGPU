# TG-005 delivery — one token through one block

Branch `feature/tg-005-block`, cut from `main` at `3a43ec7`, proposed as
[pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24). Merged into `main` as `c08c1ad`: see "Merged" below.

| Commit | Content |
|---|---|
| `db588cd` | records of the merge of pull requests 23 and 22 |
| `b5c0c88` | scope of the slice |
| `e67878e` | the second writing in Python: one block of the small model, its record, its test |
| `6941ab7` | the product of a table adds its products in a 64-bit sum that is rounded once |
| `2341432` | one token through one block, the scores of the output, the length of the working row |
| `87725d9` | scenarios B01 to B06 and their tests |
| `aa167ba` | a script records what another engine, BitGPU, gives after the first block of the pinned file |
| `7ca6fa3` | scenario B07, on the real file |
| `2c377ec` | CI reproduces the record; the real-model workflow rebuilds the record of B07 and runs it |
| `c673d2f` | a block cannot meet the overflow of the count of its working row: the comment says so |
| `97e8c4a` | the page of the block and the status documents |
| `02f4134` | the reference script rounds the size of a state once |
| `f28ce25` | the test of the reference script runs the command and counts the openings of each file |
| `5998e9a` | two tokens at an edge in the record: the largest position, a state of zeros |
| `d5ace0b` | four cases for faults that the test of the script let through |
| `bbeb391` | the mirror of the scores refuses a state of another length first |
| `3ec0413` | B03 holds the two tokens at an edge |
| `ae420a8` | two written rows more, `lanes` and `groups`: sums kept apart |
| `72b5ca7` | the scores of a row where the epsilon weighs |
| `4b47d67` | B06 holds these scores |
| `6c73a06` | the product of a table by its drawn row is held through the script |
| `ea70094` | one check for every step of the record |
| `80268f9` | a file that cannot be a record is refused before anything is computed |
| `84d2d37` | what the record gained, on the pages |
| `fb3b295` | a hard stop of the test becomes one problem among the others |
| `f568140` | implementation record |
| `e8cf594` | the real-model workflow shows the distances that B07 measures |
| `0fd4d2d` | each other way to add is held to sums made by hand |
| `98d2b5a` | the sums made by hand and the time of the script, on the pages |
| `bedcfc9` | validation record |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture, and `bedcfc9` changed none: the tested tree
is the one of `98d2b5a`.

## Evidence

[Validation record](03-validation.md). On `98d2b5a`:

- Scenarios B01 to B06 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, in runs [51967101021](https://github.com/jeremienunez/tacosGPU/actions/runs/51967101021) and [51967105351](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105351), six jobs each. The Python
  script writes the same 37 lines of the record on both Linux runners.
- B07 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 51967105333](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105333): the 12 tokens of BitGPU through the first block, each value within
  0.0001 and each size within 0.0002. Asked to run without the file, it fails. The
  record that it reads is rebuilt in the same job from three files fetched at a pinned
  revision.
- 101 deliberate faults in the Rust code, one at a time: each makes a scenario fail.
  On the real file, 28 of the 37 that change what a block computes fail B07; the nine
  others are seven ways to add, which B01 holds, and two that are no fault there.
- 97 deliberate faults in the second writing and 31 in the reference script: each
  makes its test fail.
- One full local run of 65 commands, the Python ones under Python 3.9.25 and 3.12.16:
  all passed.

## Status updates

- [TODO](../../../TODO.md): the box of the third slice is ticked, with its evidence; the tokenizer is
  the next one.
- [BDD matrix](../../../docs/BDD.md): rows B01 to B07, passed, with their runs, and a paragraph of
  evidence. 68 mapped tests, 12 planned, 80 in total.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run and the pull request.
- The [README](../../../README.md), the [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the pages
  of the [format](../../../docs/FORMAT.md), of the [memory plan](../../../docs/MEMORY.md) and of the [weights](../../../docs/WEIGHTS.md) came with the page
  of the block, in `97e8c4a`.

## Open items

- Decisions left to the owner, listed in the pull request:
  - the licence. The record of B07 is derived from files of BitGPU, a repository under
    the MIT licence. The page of the fixture names the source, its revision and its
    licence. The licence of this project is not chosen yet: whether that attribution is
    enough, and where it must be repeated, is the owner's;
  - a third-party fetch in CI. The workflow of the real model fetches three files of
    that repository at a pinned revision, each held to its length and its SHA-256. If
    the repository goes, the step fails and the committed record stays;
  - one scenario more than the scope, B07, after the owner pointed to BitGPU;
  - `Q1Matrix::gemv_f32` changed its way to add: a 64-bit sum rounded once. Q11 to Q14
    did not change by one word;
  - five written rows and ten other ways to add, where the scope had three and five;
  - a block writes the table of the position at each call, 28 times for one token of
    the pinned model; the cost was not measured apart;
  - five Python files where the scope had one, and `small_model` moved into the script
    of the weights.
- Not covered: the 28 blocks in one call; the keys and the values of a text, kept and
  bounded; a text cut into tokens; the scores of the real file in a test; the reference
  runtime; speed; a browser, a phone. See the limits of the [validation record](03-validation.md).
- Measured once and held by no test: 12 tokens through the 28 blocks of the pinned file
  give the scores that BitGPU recorded within 0.00004, with the same five highest
  tokens. A test of it belongs to the slice that chains the blocks.
- Still open from earlier slices: the second writing of the positions rounds the size
  of a head twice, in three places; the value of 256 for the limit of the script of the
  configuration; two merged tools that look at a file more than once,
  `scripts/model_reference.py` and `scripts/reference_outputs.py`; the ceiling of the
  script of the weights counts values, not bytes of memory.

## Correction of pull request 24

The owner reviewed [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) at `5a82d14`: four remarks of the third
priority, no blocking fault. The correction is on `correction/tg-005-block/pr-24`, cut
from the feature branch at that commit and proposed as [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25)
into the feature branch, and merged there as `a738cf8` on the owner's word.

| Commit | Content |
|---|---|
| `ce4910c` | the regression cases, tests alone |
| `cd50196` | P3.2: the two paths in both lists of the workflow of the real model, as the review writes them |
| `9e6fc12` | P3.3: the script records the second token alone, 38 lines; what `distinct` holds |
| `39fd040` | of the same kind as P3.4: two more exchanges between ways to add, 29 sums |
| `5151e47` | P3.1 and the pages: what B07 shows of positions, the limit at 16,777,216, the `alone` line, the paths |

The sum of P3.4 is in `ce4910c`: it passes on the code as it was, and fails when one of
the two ways is written as the other. The commit that adds this section carries the
records and changes no code, test, workflow or fixture: the tested tree is the one of
`5151e47`.

Evidence: [validation record](03-validation.md#review-of-pull-request-24-ce4910c-to-5151e47). Runs [51975294800](https://github.com/jeremienunez/tacosGPU/actions/runs/51975294800) and
[51975381401](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381401) passed on `5151e47`, six jobs each, and [51975381420](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381420) on the real file. The owner
asked that the whole of the validation not be replayed: the tests ran once locally,
those that the changes touch, and the failures before the correction are local.

Left to the owner:

- 18 modules that the scripts of the workflow of the real model import in chain are in
  neither of its lists. Listing them makes it start more often;
- a commit of the same kind that can be refused apart, `39fd040`;
- the `alone` line holds one token in one block. More such lines would hold more, each
  for the time of one step of the script, about ten seconds.

## Merged, 2026-12-26

- [Pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25) into the feature branch: merge commit `a738cf8`, on the owner's
  word. The checks of pull request 24 passed again there, read and not replayed
  locally: [validation record](03-validation.md#after-the-merge-of-the-correction-2026-12-26).
- [Pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) into `main`: merge commit `c08c1ad`, by the owner, without a
  further remark. CI on `main`: [run 51976900479](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900479), six jobs passed, and
  [run 51976900473](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900473) on the real file.

The decisions listed for the owner stay as delivered.

## Next action

On `feature/tg-005-tokenizer`, scope the fourth slice of TG-005: the tokenizer of the
pinned model, held against the token ids of the [reference run](../../../docs/REFERENCE.md).
