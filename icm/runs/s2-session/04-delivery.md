# TG-005 delivery — the tokens of a text through every block

Branch `feature/tg-005-session`, cut from `main` at `fbc3634`, proposed as
[pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27). Not merged.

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

## Next action

Once pull request 27 is merged, cut `feature/tg-005-text` from `main` and scope the
sixth slice of TG-005: a text through the model. The template of the model alone writes
the markers as tokens, and what a person typed is read with `Markers::AsText`; the
parts of a text that arrive apart are joined before the cut; a long piece is never cut
to fit a row; a text is put back together from tokens that share a character.
