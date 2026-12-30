# TG-013 · Implementation: the Python reference, then what the core reads

This stage is open and not finished. What exists on 30 December 2026 is the reference
that the [scope](01-scope.md) asks for before any Rust code: 64-bit floats, tables
brought back to the plain basis, the convolution on the whole text at once, stated
tolerances. On top of it, the core now reads a hybrid file: its ternary tables, its
rotation, the rounding of the `int8` rule and its configuration, as the
[second part](#second-part-what-the-core-reads) says. **No Rust code computes a block
of the hybrid graph yet**: twenty-one scenarios of
[hybrid.feature](../../../features/hybrid.feature),
[quantization.feature](../../../features/quantization.feature) and
[gguf.feature](../../../features/gguf.feature) are implemented, and those of the blocks
are still planned.

## What was written

| Path | Role |
| --- | --- |
| [hybrid_ptq.py](../../../scripts/hybrid_ptq.py) | PTQ1_0 block and Walsh–Hadamard rotation, each written twice |
| [hybrid_model.py](../../../scripts/hybrid_model.py) | keys, tensors, tables in the plain basis; refuses what it does not compute |
| [hybrid_reference.py](../../../scripts/hybrid_reference.py) | the reference, a whole text at once |
| [hybrid_steps.py](../../../scripts/hybrid_steps.py) | the second writing, token by token on stored tables |
| [hybrid_math.py](../../../scripts/hybrid_math.py) | exponential, sine and power identical on every machine |
| [hybrid_small.py](../../../scripts/hybrid_small.py) | writes the file of a small model |
| [hybrid_compare.py](../../../scripts/hybrid_compare.py), [hybrid_records.py](../../../scripts/hybrid_records.py) | named bounds, comparison, records |
| [fixtures/hybrid](../../../fixtures/hybrid/README.md) | settings of two small models, bounds, shapes, four records |
| [docs/HYBRID.md](../../../docs/HYBRID.md) | the graph, the rules, the bounds, the limits |
| [hybrid.feature](../../../scripts/tests/hybrid.feature), [its tests](../../../scripts/tests/test_hybrid_reference.py) | six scenarios that judge the reference itself |

## Decisions

- **Scenarios of the reference stay out of the product registry.** No Rust test can
  carry them. They live in `scripts/tests`, each with one `bdd_` function, and were
  written as planned before the scripts.
- **Two writings, then a real program.** The second writing shares the reading of the
  file with the first, so both small files were also given to PrismML llama.cpp
  `b12397`. With its two 16-bit roundings reproduced, the reference gives its
  log-probabilities to about one millionth; the figures are in the
  [hybrid page](../../../docs/HYBRID.md#checked-against-the-real-program). That program is
  a witness only: nothing of it is linked, copied or run by this repository.
- **One record per activation rule.** `float` and `int8/32` do not give the same
  states. A comparison across rules is refused.
- **The `int8/32` rule keeps the exact step of a group**, as the lab kernels do. The
  witness keeps it as a binary16: its outputs are close, not equal.
- **Bounds in one table**, [tolerances.tsv](../../../fixtures/hybrid/tolerances.tsv), read
  by the scripts and shown by the page; a test refuses a bound written elsewhere.
- **No NumPy.** The reference stays in plain Python, as the other oracles: a record is
  rebuilt in about seven seconds.

## Deviations and open points

- The reference came before the failing Rust tests that the pointer of the active run
  names as the next action. They are the next step.
- **Near ties under `int8`.** A 32-bit path can round the other way a value that sits
  within its own noise of a half step; one such rounding moved the log-probabilities of
  the witness by 0.026. The bound `states` alone cannot judge an `int8` path: the rule
  for near ties is to be decided with the first 32-bit path.
- The lab kernels fix the head of 256 values and the state of 128 of the real files and
  round by dispatches of 512 values. The small models need kernels that read these
  sizes from the file and work by blocks of 128.

## Second part: what the core reads

| Path | Role |
|---|---|
| [ptq1/](../../../crates/tacosgpu-core/src/ptq1/mod.rs) | view of the ternary tables of a file, the reference product and the product through sums |
| [tensor_type.rs](../../../crates/tacosgpu-core/src/gguf/tensor_type.rs) | GGML type 143 in the reader of directories |
| [int8_groups.rs](../../../crates/tacosgpu-core/src/operators/int8_groups.rs) | the rounding of the `int8/<n>` rule |
| [hadamard.rs](../../../crates/tacosgpu-core/src/operators/hadamard.rs) | the rotation of a row, in place |
| [hybrid/](../../../crates/tacosgpu-core/src/hybrid/mod.rs) | the configuration of a hybrid file: keys, rotation, signs, names, tensors, lengths |
| [hybrid_directory.py](../../../scripts/hybrid_directory.py), [hybrid_configuration.py](../../../scripts/hybrid_configuration.py) | the records of configuration, with no code of the engine |
| [fixtures/hybrid](../../../fixtures/hybrid/README.md) | six records of configuration and one of rounded groups |

Scenarios q17 to q23, g11 to g13, h02 to h04, h12 to h17 and r06 each have one Rust
test, written and seen failing before the code it judges. For h02 and h12 the failure
was not kept at the time; it was shown afterwards on the commit that precedes the code.

### Decisions

- **A file is read whole or not at all.** The reader asks for every key with one type,
  refuses a key of the two families that it does not read, and applies none of the
  defaults of llama.cpp. It is stricter than that program on five points listed in the
  [limits](../../../docs/HYBRID.md#limits); the four pinned files pass.
- **Signs by width, not by table.** The file gives one row of signs per input width;
  the reader checks that each width is one that a rotated table reads, and names the
  first table left without signs.
- **The lengths are fixed before the blocks.** `session_len` and `working_len` say what
  a session and a block need for a context. The working row is a definition that the
  first block in Rust must fit in or revise, with its script and its records.
- **Records of the real directories.** The four pinned files are several GiB and stay
  outside Git; what their directories hold is recorded once, and the Rust tests rebuild
  each directory without a weight. The 2B file was fetched for this, earlier than
  planned.
- **The dense reader is unchanged in what it accepts.** Three of its helpers became
  visible inside the crate, and one was rewritten on a shared function; its four
  scenarios pass as before, and r06 holds that a dense file with a key of the rotation
  is still refused.
- **Deliberate faults.** Sixty-one faults were planted one at a time in the new code;
  the tests were strengthened until each one that changes a result is caught.

### Deviations and open points

- r06 is a scenario of the dense configuration, filed in
  [hybrid.feature](../../../features/hybrid.feature): the file of the configuration was
  outside what this part could change.
- [GGUF.md](../../../docs/GGUF.md), [BDD.md](../../../docs/BDD.md) and
  [CONFIGURATION.md](../../../docs/CONFIGURATION.md) were outside too. They do not name
  type 143, the three new refusals or the new counts of scenarios.
- The sections of the positions of the two small models changed so that they cover
  their pairs exactly; the four records of states changed by one checksum each.
- On a 32-bit machine the directory of the 27B file is refused by the reader of
  directories: its test says so in place of comparing a configuration.
- Near ties under `int8` are still to be decided, before the first block.

## Commands

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/tests/test_hybrid_reference.py
python3 scripts/check_bdd.py && python3 scripts/check_icm.py && python3 scripts/check_layout.py
```
