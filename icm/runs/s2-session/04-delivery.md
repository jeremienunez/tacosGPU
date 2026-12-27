# TG-005 delivery — the tokens of a text through every block

Branch `feature/tg-005-session`, cut from `main` at `fbc3634`, proposed as
[pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27). Merged into `main` as `b84bf96`: see "Merged" below.

| Commit | Content |
|---|---|
| `9caa7fc` | records of the merge of pull request 26 |
| `a2366c5` | scope of the slice |
| `bb7e407` | a script takes the tokens of two texts through the two blocks of the small model, in a second writing, and records them |
| `c500e9a` | a script records the scores that BitGPU keeps after the last block of the pinned model |
| `23453a8` | the cache of a text and one token through every block, in the core |
| `49f798e` | scenarios S02 to S08 and their tests |
| `1354880` | the two workflows: the records found again, S08 on the real file |
| `ddfe0a2` | the page of the cache and the status documents |
| `25e7f7e` | implementation record |
| `abd6c8a` | the smallest gap of the high scores is 1/1024, with a test of its edge |
| `e006125` | validation record, and its link on the page |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture, and `e006125` changed none: the tested tree
is the one of `abd6c8a`.

## Evidence

[Validation record](03-validation.md). On `abd6c8a`:

- Scenarios S02 to S07 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, with each table of the classes of characters, in runs [52021468471](https://github.com/jeremienunez/tacosGPU/actions/runs/52021468471) and
  [52021588032](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588032), six jobs each. The record of the small model is found again line for line
  on both Linux runners.
- S08 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 52021588039](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588039), after the record that it reads was rebuilt in the same job from the
  files of BitGPU fetched at the pinned revision. Asked to run without the file, it
  fails. The largest distance is 2.861023e-5 for a score and 4.8828125e-4 for a size, on
  both runners and in the local run; the test requires less than 2.0e-4 and 2.0e-3.
- 44 deliberate faults in the Rust code, each caught. 32 in the scripts: 31 caught, and
  one that changed nothing, which showed a control with no edge; since `abd6c8a` the
  control has one, and the 14 faults of that script are each caught.
- One local run of 35 commands on the tree of `25e7f7e`, the script ones under Python
  3.9.25 and 3.12.16: all ended as they must. After `abd6c8a`, what that commit touches.

## Status updates

- [TODO](../../../TODO.md): the box of the fifth slice is ticked, with its evidence; a text through
  the model, then the sampler and S01, are the next ones.
- [BDD matrix](../../../docs/BDD.md): rows S02 to S08, passed, with their runs, and a paragraph of
  evidence. 86 mapped tests, 12 planned, 98 in total. The line of the test layers says
  that S08 holds the scores of the engine against another engine, not against the
  reference runtime.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run and the pull request.
- The [README](../../../README.md), the [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the pages
  of the [block](../../../docs/BLOCK.md) and of the [memory plan](../../../docs/MEMORY.md) came with the page of the cache, in
  `ddfe0a2`.
- [The page](../../../docs/SESSION.md) gained, with the validation record, its link to it and one
  sentence: both runners print the distances of the local run.

## Open items

- Decisions left to the owner, listed in the pull request:
  - three refusals are written and reached by no test, because no file gives what
    reaches them: `SizeOverflow` from `KvCache::new`, `SizeOverflow` and `InvalidShape`
    from `advance`. They could be removed, or reached through a function made for the
    tests: neither was done;
  - a cache knows two sizes of the model that it was cut for, the number of blocks and
    the length of a key. A cache cut for another model with these two sizes is taken;
  - the memory plan does not add the rows of a text by itself: the page gives them for
    the pinned model at context 512, and S03 holds them;
  - the record of S08 comes from the repository of another project, BitGPU, under the
    MIT licence: one file more is fetched from it in the workflow of the real model. If
    that repository goes, the step that rebuilds the record fails, and the committed
    record stays;
  - the distance of a size in S08, 0.002, was fixed after the first run, which measured
    0.00049.
- Not covered: a text, a template, the parts of a text joined before the cut, a text
  put back together from tokens; a token chosen by the engine, and S01; anything that
  goes back in a cache or slides; keys and values in 16 or 8 bits; the distance to the
  reference runtime; speed; a device. See the limits of the [validation record](03-validation.md#limits-of-this-evidence).
- Held on the small model alone: a full cache, and every refusal of a token.
- Still open from earlier slices: the licence of this project and of the records that
  derive from llama.cpp, from Unicode data and from the owner's study; which table of
  the classes is the default once both are measured on a device; the modules that the
  scripts of the real-model workflow import in chain are in neither of its lists of
  paths; the second writing of the positions rounds the size of a head twice, in three
  places; the value of 256 for the limit of the script of the configuration; two merged
  tools that look at a file more than once, `scripts/model_reference.py` and
  `scripts/reference_outputs.py`; the ceiling of the script of the weights counts
  values, not bytes of memory.

## Correction of pull request 27

The owner reviewed [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) at `e0be4d8`: one fault of the second
priority and two optional remarks of the third. The correction is on
`correction/tg-005-session/pr-27`, cut from the feature branch at that commit and
proposed as [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into the feature branch, and merged there as
`c5b47c3` on the owner's word.

| Commit | Content |
|---|---|
| `447316b` | the regression cases of S03 and S05, scenario and tests alone |
| `964cdc2` | the test of the paths requires two modules more, test alone |
| `a01af6d` | P2: `cache_len` refuses a length whose bytes pass `isize::MAX`, as the review writes it |
| `87241ab` | P3: `advance` refuses a cache of a longer context than the weights were trained for, as the review writes it |
| `66cb701` | P3: `operator_float32.py` and `operator_oracle.py` in both lists of the workflow of the real model |
| `b5a43de` | the pages of the cache, of the block and of the memory plan |
| `ca2bf60` | the comment of the refusal in the code |

The commit that adds this section carries the records and changes no code, test,
workflow or fixture: the tested tree is the one of `ca2bf60`.

Evidence: [validation record](03-validation.md#review-of-pull-request-27-447316b-to-ca2bf60). Runs [52026948801](https://github.com/jeremienunez/tacosGPU/actions/runs/52026948801) and
[52026973571](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973571) passed on `ca2bf60`, six jobs each, and [52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564) on the real file, on
x86-64 at its second attempt: the first stopped on a 503 answer of the server that
holds the files of BitGPU. The tests ran once locally, more widely than for remarks of
the third priority because the fault is in the core; the failures before the
correction are local. 14 deliberate faults on the new lines, each caught.

Left to the owner:

- three other lengths, in slices that are merged, are held against `usize` alone, as
  `cache_len` was: `block_working_len`, `Tokenizer::working_len` and
  `Q1Matrix::byte_len`. B05 and D07 hold that limit as the largest length given. No
  file known comes near it; a correction of their own can follow;
- the control of the row is held by the WASM32 job alone: no 64-bit machine reaches it
  with a model that exists;
- 16 Python modules and two support files of the Rust tests are still in neither list
  of the workflow of the real model;
- the step that fetches the files of BitGPU asks four times in seven seconds. A longer
  wait might have passed the 503 of this run; the workflow is not changed for it here.

## Merged, 2026-12-27

The owner gave his word for both merges at once.

- [Pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into the feature branch: merge commit `c5b47c3`, at 06:26 UTC. The
  checks of pull request 27 passed again there, read and not replayed locally:
  [validation record](03-validation.md#after-the-merge-of-the-correction-2026-12-27).
- [Pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) into `main`: merge commit `b84bf96`, at 06:32 UTC, once those
  checks were green. CI on `main`: [run 52069339470](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339470), six jobs passed, and
  [run 52069339456](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339456) on the real file, on both architectures.
- The automatic review that the repository runs on a pull request found nothing on
  `e0be4d8`. It did not run on pull request 28: the account had reached its limit of
  reviews.

The decisions listed for the owner stay as delivered.

## Next action

Scope the sixth slice of TG-005, a text through the model, on `feature/tg-005-text`
cut from `main` at `b84bf96`. The template of the model alone writes the
markers as tokens, and what a person typed is read with `Markers::AsText`; the parts of
a text that arrive apart are joined before the cut; a long piece is never cut to fit a
row; a text is put back together from tokens that share a character.
