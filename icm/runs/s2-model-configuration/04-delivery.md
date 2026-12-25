# TG-005 delivery — the configuration of a model, read from its file

Branch `feature/tg-005-model-configuration`, cut from `main` at `9c958b6`, proposed as
[pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `1246631` | records of the merge of pull requests 19 and 18 |
| `c8f0ff6` | scope of the slice |
| `41fd184` | the memory plan reads its declared figures apart from the check of its tensors |
| `4794588` | the second writing in Python, its test, the two records and the manifest of the small model |
| `e070181` | the configuration: the keys, the table of 13 sorts of tensors, the census, five refusals |
| `884ff38` | scenarios R01 to R05 and their tests |
| `bab435f` | CI reproduces the two records; the real-model workflow runs R05 on the pinned file |
| `8d81e36` | the configuration page and the status documents |
| `ce47318` | implementation and validation records |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture: the tested tree is the one of `8d81e36`.

## Evidence

[Validation record](03-validation.md). On `8d81e36`:

- Scenarios R01 to R04 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, in runs [51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369) and [51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727), six jobs each. The Python
  script writes the same 38 lines of both records on both Linux runners.
- R05 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743): the 10 lines of its record, 32 pairs and 310 tensors, read up to
  byte 5,945,120. Asked to run without the file, it fails.
- 67 deliberate faults in the Rust code, one at a time: 66 make a scenario fail on a
  64-bit machine; the last one changes nothing there, as the scenario says, and makes
  R03 fail as 32-bit WebAssembly.
- 53 deliberate faults in the script: 52 make its test fail; the last one changes
  nothing and is listed as such, with the value aimed at it.
- Eight values at an edge that both writings accept, on both models: the 16 records
  that the script writes are found line for line by the crate, in a one-time run.

## Status updates

- [TODO](../../../TODO.md): TG-005 has its own section; the box of the first slice is ticked,
  with its evidence, and three slices are listed after it.
- [BDD matrix](../../../docs/BDD.md): rows R01 to R05, passed, and a paragraph of evidence.
  57 mapped tests, 12 planned, 69 in total.
- [README](../../../README.md): the row of the scenarios names the three that need the real
  model; 59 tests as WASM32.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run.
- The [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the row of
  status of the README came with the page, in `8d81e36`.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md) and in the pull
  request: every key required; only the `yarn` extension; a key of the `qwen3.` or
  `prism.` family that is not read refused; a tensor that is not read, or stored
  otherwise, refused; the figures of a configuration not writable by hand; five more
  refusals in the type of the memory plan; the tensors judged after the keys; the two
  plans decide what they accept; the pinned figures tested twice. Two more came with
  the work:
  - the script refuses a frequency base one float over 1 with an extension, which the
    crate reads: the [limit of the oracle of the positions](../../../docs/POSITIONS.md#limits), stated in the
    [configuration page](../../../docs/CONFIGURATION.md) and held by both tests;
  - R05 also requires that the memory plan reads the same seven figures in the real
    directory.
- Not covered: nothing is computed with a configuration yet; no weight is read; one
  real file; no comparison with the reference runtime; no speed; no browser; no device.
  See the limits of the [validation record](03-validation.md).
- Still open from earlier slices: the second writing of the positions rounds the size
  of a head twice, in three places.

## Next action

The owner reviews pull request 20. After its merge, scope the second slice of TG-005:
the block that puts the operators of TG-004 together with the weights of the file, the
views of its tables and gains first, then one block on one token.
