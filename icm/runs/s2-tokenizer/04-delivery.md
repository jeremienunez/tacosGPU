# TG-005 delivery — the tokenizer

Branch `feature/tg-005-tokenizer`, cut from `main` at `c08c1ad`, proposed as
[pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26). Merged into `main` as `fbc3634`: see "Merged" below.

| Commit | Content |
|---|---|
| `9f84626` | records of the merge of pull requests 25 and 24 |
| `969eca5` | scope of the slice |
| `91a425f` | a script reads the classes of the characters in the source of llama.cpp and records them |
| `f99f96c` | a script drives `llama-tokenize` and records its tokens, for a small vocabulary and for the pinned model |
| `3fceddf` | the owner's study of the cut, taken into the scope |
| `bf89311` | a script writes the two tables of the classes from their record, or finds them again |
| `1c603a4` | one control of the reading of the classes asked more than it needed |
| `d8795aa` | `reference_pieces`, built with llama.cpp, writes where it ends each piece; the record of the 52 texts; the campaign |
| `769dd11` | the third way to read the markers in the records, and the texts of the study on the pinned model |
| `8d5fef5` | the script that writes the small vocabulary refuses a record that is not one |
| `d40f8d3` | the tokenizer of a model file, in the core |
| `879ba01` | scenarios D01 to D11 and their tests |
| `1a2da22` | the benchmark of the cut, with each table |
| `eade901` | the three workflows: each table, the records found again, the campaign cut |
| `738ab05` | the page of the tokenizer and the status documents |
| `9d4678e` | implementation record |
| `6121406` | one line of a test, for the Clippy of the CI |
| `61ad01a` | the read of a character is always put in line |
| `8410d36` | the figures of the cut after that, on the page and in the implementation record |
| `3229d33` | validation record, and its link on the page |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture, and `3229d33` changed none: the
tested tree is the one of `8410d36`.

## Evidence

[Validation record](03-validation.md). On `8410d36`:

- Scenarios D01 to D07, D09 and D10 pass on x86-64, on native ARM64, as WASM32 under
  Node.js and with Rust 1.81, with the standard table and with the tiny one, in runs
  [52007046815](https://github.com/jeremienunez/tacosGPU/actions/runs/52007046815) and [52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070), six jobs each.
- D08 passes on the real pinned file on x86-64 and on native ARM64, with each table, in
  [run 52007053120](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053120). Asked to run without the file, it fails.
- In [run 52007053013](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053013), on both architectures, llama.cpp is built at the pinned revision;
  the four records are found again line for line; the campaign is built with the
  SHA-256 of the owner's study for its 133,481 texts and for its 3,583,260 ends; D11
  fails without the campaign and passes on it with each table.
- 136 deliberate faults in the Rust code with the standard table: 135 make a scenario
  of the usual run fail, one fails D08 on the real file only. 47 with the tiny table,
  each caught. 115 in the scripts, each caught.
- One local run of 24 Rust commands on the tested tree and one of 35 script commands,
  these under Python 3.9.25 and 3.12.16: all ended as they must.

## Status updates

- [TODO](../../../TODO.md): the box of the fourth slice is ticked, with its evidence; the cache of
  the keys and the values, the session and the sampler are the next ones.
- [BDD matrix](../../../docs/BDD.md): rows D01 to D11, passed, with their runs, and a paragraph of
  evidence. 79 mapped tests, 12 planned, 91 in total. The line of the test layers says
  that D08 holds the tokens of the engine against the reference run.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run and the pull request.
- The [README](../../../README.md), the [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the pages
  of the [model](../../../docs/MODEL.md), of the [memory plan](../../../docs/MEMORY.md), of the [reference run](../../../docs/REFERENCE.md) and of the
  [block](../../../docs/BLOCK.md) came with the page of the tokenizer, in `738ab05`.
- [The page](../../../docs/TOKENIZER.md) gained, with the validation record, its link to it and one
  sentence made exact: three of the four builds of the benchmark are the same files
  with and without the attribute of `61ad01a`.

## Open items

- Decisions left to the owner, listed in the pull request:
  - the licence. The record of the classes is read in a table of llama.cpp, under the
    MIT licence; the two tables are that record in another form, and are those of the
    owner's study, built from Unicode data; the 52 texts and the rules of the campaign
    come from the study. The archive of the study carries `LICENSE-llama.cpp.txt` and
    `LICENSE-Unicode.txt`. The licence of this project is not chosen yet: whether these
    notices must be repeated here, and where, is the owner's;
  - two files of bytes in the repository, 8,328 and 4,473 bytes, with an exception to
    the `*.bin` of `.gitignore`, by their full path;
  - which table is the default. The standard one, as the study asks, until both are
    measured on a device. In the runs of this slice the standard table is the faster
    one on every text since `61ad01a`: one local run and one run of the runners;
  - a file gives a tokenizer only with the seven keys as the pinned file has them, and
    any other key of the family `tokenizer.` but the template and the padding token
    gives none;
  - a vocabulary in which a marker ends as another begins is refused;
  - `Markers::AsText` has no line in the record of the pinned model: D08 holds it in
    part, and a measure made once holds the rest;
  - eleven scenarios where the first scope had eight, and a second program built with
    llama.cpp in the reference workflow.
- Not covered: a chat template; the parts of a text joined before the cut; a text put
  back together from tokens that share a character; normalization; another tokenizer
  than `gpt2` with the cut of `qwen2`; speed on a device. See the limits of the
  [validation record](03-validation.md#limits-of-this-evidence).
- Held by one scenario on the real file, or by a unit test: a merge that waited and
  whose pair has changed is dropped (D08 alone); the place of an entry among equal
  ranks in the queue (the unit test alone). Four more merges in the small vocabulary
  would show the first in the usual run.
- Measured once and held by no test: the 1,110,404 tokens of the study on the pinned
  file; the tokens of `Markers::AsText` on the pinned file against `llama-tokenize`.
- The refusals `SizeOverflow` are reached by no test.
- Still open from earlier slices: 18 modules that the scripts of the real-model workflow
  import in chain are in neither of its lists of paths; the second writing of the
  positions rounds the size of a head twice, in three places; the value of 256 for the
  limit of the script of the configuration; two merged tools that look at a file more
  than once, `scripts/model_reference.py` and `scripts/reference_outputs.py`; the
  ceiling of the script of the weights counts values, not bytes of memory.

## Merged, 2026-12-26

- [Pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26) into `main`: merge commit `fbc3634`, by the owner, at 21:25 UTC,
  without a remark. The automatic review that the repository runs on a pull request
  ended on `d8bed8b` without a finding.
- CI on `main`: [run 52010905648](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905648), six jobs passed; [run 52010905753](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905753) on the real file, on
  both architectures; [run 52010905576](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905576), where llama.cpp is built and the four records are
  found again, on both. The tree is the tree of `d8bed8b`: nothing was replayed locally.

The decisions listed for the owner stay as delivered.

## Next action

On `feature/tg-005-session`, cut from `main` at `fbc3634`,
scope the fifth slice of TG-005: the bounded cache of the keys and the values, and the
28 blocks chained for the tokens of a text. What the study asks of the consumer of the
tokenizer goes into that scope: the template alone writes markers as tokens; the parts
of a text are joined before the cut; a long piece is never cut to fit a row.
