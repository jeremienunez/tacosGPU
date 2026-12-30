# TG-013 · Implementation: the Python reference, what the core reads, what it computes

This stage is open and not finished. What exists on 30 December 2026 is the reference
that the [scope](01-scope.md) asks for before any Rust code: 64-bit floats, tables
brought back to the plain basis, the convolution on the whole text at once, stated
tolerances. On top of it, the core now reads a hybrid file: its ternary tables, its
rotation, the rounding of the `int8` rule and its configuration, as the
[second part](#second-part-what-the-core-reads) says, and computes what a block of each
kind adds to its state before the feed-forward layer, as the
[third part](#third-part-what-the-core-computes-for-a-block) says. **No Rust code runs a
whole hybrid model yet**: thirty-three scenarios of
[hybrid.feature](../../../features/hybrid.feature),
[quantization.feature](../../../features/quantization.feature) and
[gguf.feature](../../../features/gguf.feature) are implemented, and those of the session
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
  for near ties came with the first 32-bit path, in the
  [third part](#third-part-what-the-core-computes-for-a-block).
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
- Near ties under `int8` were still to be decided when this part was written: the third
  part decides them.

## Third part: what the core computes for a block

Scenarios h05 to h07, h18 to h24, h32 and h33 of [hybrid.feature](../../../features/hybrid.feature):
the convolution, the memory of a recurrent block and the attention with its gate, each
held alone to the Python reference, then the two kinds of block stage by stage under
both activation rules, and what a block refuses. The tests of the computations were
written first and seen failing; the test of the refusals came with the deliberate faults.

| Path | Contents |
|---|---|
| `crates/tacosgpu-core/src/mixer/` | `Floats`, the operators of a recurrent block, `Activation`, `Mixer` and its stages for the two kinds of block |
| `crates/tacosgpu-core/src/operators/int8_groups.rs` | `int8_round_f32`, the rounding of the rule `int8/<group>` in place |
| `crates/tacosgpu-core/src/elementary/square_root.rs` | a 64-bit square root for sums of squares |
| `crates/tacosgpu-core/tests/hybrid_recurrent.rs`, `hybrid_blocks.rs` | twelve scenarios; `support/hybrid_parts.rs` reads the records, `support/hybrid_small.rs` draws the weights of the small model |
| `scripts/hybrid_parts.py`, `hybrid_recurrence_cases.py`, `hybrid_attention_cases.py` | the records of parts and of cases, written by `hybrid_records.py` |

### Decisions

- **A path is judged stage by stage under `int8`.** The open point of the first part is
  closed this way: the reference records what enters and leaves each operator of two
  blocks, and lists the roundings within the bound `near_tie` of a tie. A stage starts
  from the recorded values of the one before it. A rounding may take the step beside
  the recorded one at a listed place, and nowhere else; everything else is held to
  `states` with no exception. [HYBRID.md](../../../docs/HYBRID.md#how-a-path-is-judged-under-int8)
  gives the rule. Jérémie has not confirmed it yet.
- **Weights stay in the file.** `Floats` reads a 32-bit tensor four bytes at a time when
  a value is used: the taps, the two tables of gates and the rates of a recurrent block
  are not copied into the working row, which has no room for them.
- **The memory is never left half written by a refusal** of the convolution or of the
  memory of a head: both compute every result before they keep the first.
- **Sums in 64 bits, one rounding**, for the convolution, the rates and the memory. The
  memory itself and its inputs are 32-bit floats.
- **Two scenarios were added.** h32, for the recurrent block as a whole and for the rule
  on roundings: the catalogue held the block of attention (h07) but no scenario for the
  recurrent block from its input to its output. h33, for what a block refuses. Their
  numbers come after h25 to h31, which the catalogue keeps for the session.
- **Deliberate faults.** One hundred faults were planted one at a time in the new code,
  and seventy in the records: a value moved by a hundredth of the largest of its row.
  Every fault in a record failed a test. Twenty-three faults in the code failed none
  at first, nearly all in refusals: a row accepted when too long, a memory half written
  before a refusal, two thresholds of the rates, the precision of the square root. The
  tests were completed, and the cases of the rates gained gates of five on each side.
  One of these tests found a stage that wrote before it refused: `attention_project`
  wrote a key, then refused a value of another length. It now checks both first.

### Deviations and open points

- **Parts are recorded for model `a` only**, for its first recurrent block and its first
  block of attention, and the memory of two value heads per token: the records weigh
  260 KB. Model `b` and the other blocks are held state by state with the session.
- **No rounding of the records falls on the other side for the engine** on this machine:
  the six listed near ties are rounded as the reference does. The exception of the rule
  is held by a test of the judge itself, on a row built for it.
- **One fault of the last pass does not compile**, so it tests nothing: it replaced the
  refusal of more tokens than the rows count by a shorter row, which the attention
  operator refuses in the same way. The 169 others fail a test.
- **The working row holds one row of `inner_size` and one of `state_size` more than the
  recurrent mixer uses.** The formula of the second part is unchanged; the block as a
  whole decides with the session.
- **The feed-forward layer, the residual additions and the session are not written.**
  A mixer gives what a block adds to its state, nothing more.

## Commands

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/tests/test_hybrid_reference.py
python3 scripts/check_bdd.py && python3 scripts/check_icm.py && python3 scripts/check_layout.py
```
