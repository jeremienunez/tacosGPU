# TG-013 · Implementation: the Python reference, what the core reads, what it computes

This stage closed on 30 December 2026. What it wrote starts with the reference
that the [scope](01-scope.md) asks for before any Rust code: 64-bit floats, tables
brought back to the plain basis, the convolution on the whole text at once, stated
tolerances. On top of it, the core reads a hybrid file: its ternary tables, its
rotation, the rounding of the `int8` rule and its configuration, as the
[second part](#second-part-what-the-core-reads) says; it computes what a block of each
kind adds to its state, as the
[third part](#third-part-what-the-core-computes-for-a-block) says; and it takes a text
through a whole model token by token, on the processor, as the
[fourth part](#fourth-part-a-session-and-the-real-files) says. The 35 scenarios of
[hybrid.feature](../../../features/hybrid.feature) are implemented. The tokenizer
reads their vocabulary and the command line generates with them, as the
[fifth part](#fifth-part-text-settings-and-the-command-line) says. **No GPU path of this
repository reads these files yet, and nothing here is a speed.**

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
- **The working row held one row of `inner_size` and one of `state_size` more than the
  recurrent mixer uses.** Closed by the
  [fourth part](#fourth-part-a-session-and-the-real-files): the length is now exact.
- **The feed-forward layer, the residual additions and the session were not written**
  at the end of this part. They are the fourth part.

## Fourth part: a session and the real files

Scenarios h08 to h11, h25 to h31 and h34 of
[hybrid.feature](../../../features/hybrid.feature): a text taken through a whole model
token by token, its states never mixed with those of another text, what a session
refuses, the choice of the tokens and each reason to stop; then the four pinned files,
held to the reference runtime. The tests of h08 to h11 were written first and seen
failing. Those of h25 to h31 were registered as planned before the code and written
after it: each one passed at its first run, and the deliberate faults below say what
they catch. h34 was added after those faults, for refusals that no test held.

| Path | Contents |
|---|---|
| `crates/tacosgpu-core/src/hybrid/weights.rs`, `payloads.rs`, `stops.rs` | `HybridWeights`, the weights of a file checked once and given as views; `StopTokens`, the tokens that end a generation |
| `crates/tacosgpu-core/src/hybrid_session/` | `HybridSession`, `advance`, `write_last`, `write_scores`, `HybridGreedy` and `GreedyRequest` |
| `crates/tacosgpu-core/src/mixer/product.rs`, `feed_forward.rs`, `whole.rs` | `TableProduct` with `Direct` and `BySums`; the feed-forward layer; `Mixer::block`, a whole block |
| `crates/tacosgpu-core/tests/hybrid_session.rs`, `hybrid_catalogue.rs`, `hybrid_allocation.rs`, `hybrid_gap.rs`, `hybrid_payloads.rs` | eleven scenarios on the small models; `support/hybrid_run.rs` walks a model and judges a session, `support/hybrid_gap.rs` names the first gap |
| `crates/tacosgpu-core/tests/hybrid_real.rs` | h30, ignored by default; `support/hybrid_reference.rs` reads what the reference runtime gave |

### Decisions

- **The weights are bound once.** `HybridWeights::read` checks the directory, then every
  payload: each tensor whole, no scale and no 32-bit value infinite or NaN. Nothing is
  checked again when a token goes through.
- **The rule and the context belong to the session.** The caller chooses a context from
  one to the trained one when it makes the session, and lends rows cut for it.
  `working_len` is now exact: the width, plus the longest need among the kinds of block
  that the model has. This closes the open point of the third part, and changes the
  lengths of the six records of configuration.
- **A failure inside a block spoils the session.** It leaves a memory half written: the
  session gives that failure to every token until its `reset`. Every refusal before the
  lookup leaves the rows as they were.
- **The product of a table is a trait.** `Direct` and `BySums` are the two products of
  the crate; a session takes any `TableProduct`. The tests give it a product that
  watches the rows, and a GPU path will give its own.
- **Five tokens end a generation, not two.** The plan expected two. The reference
  runtime prints the tokens at which it ends a generation: for each of the four pinned
  files, the same five. `StopTokens::read` takes them from the file: the end of text
  that it names, and the tokens of its vocabulary that carry one of five names. The
  test of the real files holds the two lists against each other.
- **A whole session is judged through its near ties under `int8`.** The records list the
  roundings of a session that sit within `near_tie` of a tie. At such a place, and
  nowhere else, the engine may give the step beside the recorded one; the product of
  the tests counts it and puts the recorded step back. Of the 77 listed roundings of
  model `a` the direct product gave one beside the record, the product by sums none;
  of the 58 of model `b`, neither gave any. Jérémie has not confirmed the rule yet.
- **A different choice on a real file is classed by its lead.** A near tie when the two
  choices are each other's second candidate and both leads are under a setting, 0.05
  of log-probability by default; else a gap to explain, which fails the test.
  Jérémie confirmed the setting on 30 December 2026.
- **H01 stays planned.** [HYBRID.md](../../../docs/HYBRID.md#the-real-files) says what
  was measured and what is missing.
- **Deliberate faults.** 125 faults were planted one at a time in the code of this
  part; the Pulse run keeps the list, the script and the logs. The first pass caught
  110. Of the 15 others, 14 were holes in the tests, closed since: a file whose payload
  is cut or holds a value that is no number, which no test gave to `HybridWeights::read`
  (scenario h34, added for it); a whole block and its feed-forward layer given rows of
  the wrong length; the start of a generation given a state too long or a stop token
  that the model has not; a session of the right length cut for other figures, spoiled
  or not; an end of text that carries one of the five names; a list of tokens that is
  absent; a row of sums too short; the kind that a block says it has. The last one is
  no hole: the reader of a file walks every text of a list when it opens the file, so
  the count that `StopTokens::read` checks again cannot be wrong for a directory that
  was opened. The check stays as a guard.

### What was measured on the real files

On 30 December 2026, on Linux x86-64, against PrismML llama.cpp 0.7.0-dev, build 12397,
with CUDA. [HYBRID.md](../../../docs/HYBRID.md#the-real-files) gives the tables.

- The four files give the five stop tokens of the runtime.
- Of 384 choices, 48 for each file and each rule, 382 are the runtime's. One is a near
  tie: 27B, `float`, step 24. One is to explain: 2B, `int8/32`, step 22, where the
  runtime leads by 0.049 and the rule `float` by 0.021.
- The rule `float` holds the recorded values of the 2B file at the four recorded
  stages: 1.1e-5 at most, for a bound of 1e-4.
- The two rules against each other, over the 49 inputs of the lab's evaluation
  requests:
  - 2B: 3,841 of 3,866 positions with the same first choice, 99.35 %, and a mean
    divergence of 1.1e-4;
  - 4B: 3,839, 99.30 %, and 1.8e-4;
  - 9B: 3,853, 99.66 %, and 1.1e-4;
  - 27B: 3,852, 99.64 %, and 5.6e-4, with one position at 0.96.

  All four are within the thresholds of two paths that are not meant to give the same
  bits: 98.5 % and 0.002.

### Deviations and open points

- **One choice is a gap to explain at the confirmed setting**: 2B, `int8/32`, step 22.
  The two choices are each other's second candidate; the lead of the engine, 0.068, is
  over 0.05. The rounding of the rule moves the difference between these two candidates
  by 0.089, where the rule `float` leads by 0.021. With all 48 tokens the test of the
  real files therefore fails on that file and rule; with its default of eight it passes.
- **No block of attention of a real file is compared alone.** The recorded values of the
  2B file cover the lookup, the first block, which is recurrent, the last normalization
  and the scores. The files 4B, 9B and 27B have no recorded values: they are held to
  the choices of the runtime only.
- **The reference runtime is nearer to `float` than to `int8/32` on three files of
  four.** The largest gap of log-probability on its two best candidates is 0.091 and
  0.18 for the 2B file, 0.15 and 0.20 for 4B, 0.072 and 0.083 for 9B, 0.049 and 0.089
  for 27B. On the processor that runtime rounds by groups of 32, as
  [the comparison of the small models](../../../docs/HYBRID.md#checked-against-the-real-program)
  showed; what its CUDA kernels round was not read.
- **The texts of the long measure are the lab's**, 3,866 tokens in 49 texts of 18 to 195
  tokens. A public text is not chosen yet.
- **Nothing here is a speed.** The core computes one token at a time on one thread.
  Taking 70 tokens through the 2B file took 15 s, and 224 s through the 27B file.
- **The tests of h25 to h31 came after the code**, as said above, and h34 is not in the
  catalogue of the plan: it waits for Jérémie's reading, as h32 and h33 do.
- **The reader of texts, the settings and the classing live in the tests.** The command
  line and the API of the next slice will need their own.

## Fifth part: text, settings and the command line

The tokenizer reads the vocabulary of a hybrid file, one table holds every setting, a
ledger counts the memory of a hybrid file, and `tacosgpu --model` generates with the
four pinned files. Scenarios d12 to d15 of
[tokenizer.feature](../../../features/tokenizer.feature), n01 to n04 of
[settings.feature](../../../features/settings.feature), m13 of
[memory.feature](../../../features/memory.feature) and l07 to l15 of
[cli.feature](../../../features/cli.feature) are implemented. x11 of
[text.feature](../../../features/text.feature) stays planned.

| Path | Role |
| --- | --- |
| [tokenizer](../../../crates/tacosgpu-core/src/tokenizer/mod.rs), [its page](../../../docs/TOKENIZER.md#the-cut-of-the-hybrid-files) | the cut `qwen35`, the first token, the tokens set aside |
| [settings](../../../crates/tacosgpu-core/src/settings/mod.rs) | the table, a request, its refusals, the resolved values and where each comes from |
| [hybrid_bytes.rs](../../../crates/tacosgpu-core/src/memory/hybrid_bytes.rs), [hybrid_memory.py](../../../scripts/hybrid_memory.py), [memory.tsv](../../../fixtures/hybrid/memory.tsv) | the ledger of a hybrid file and its Python reference |
| [command.rs](../../../crates/tacosgpu-cli/src/command.rs), [arguments.rs](../../../crates/tacosgpu-cli/src/arguments.rs), [admitted.rs](../../../crates/tacosgpu-cli/src/admitted.rs), [trace.rs](../../../crates/tacosgpu-cli/src/trace.rs) | the command as a function of the library, its options read through the table, the admitted files, the trace of the settings |
| [hybrid](../../../crates/tacosgpu-cli/src/hybrid/mod.rs) | the path of a hybrid file: directory, settings, plan, whole file, generation |
| [ternary.rs](../../../crates/tacosgpu-cli/src/engine/ternary.rs), [jobs.rs](../../../crates/tacosgpu-cli/src/engine/jobs.rs) | a product of a ternary table shared by rows between threads; one kind of job for both formats |
| [hybrid_command.rs](../../../crates/tacosgpu-cli/tests/hybrid_command.rs), [hybrid_pinned.rs](../../../crates/tacosgpu-cli/tests/hybrid_pinned.rs), [dense_unchanged.rs](../../../crates/tacosgpu-cli/tests/dense_unchanged.rs) | l07 to l14 on the small models; the pinned files on request; the 39 commands of the 1.7B file |
| [CLI.md](../../../docs/CLI.md#settings), [MEMORY.md](../../../docs/MEMORY.md#a-hybrid-file) | the settings, the hybrid files, their limits |

### Decisions

- **The vocabulary of a hybrid file is read as the reference runtime reads it.** The cut
  `qwen35`, the key of the first token and the tokens of type 5 go together and stay
  refused in a vocabulary of the first kind. The engine is held to `llama-tokenize` of
  the reference runtime on 148 texts with a small vocabulary and, on request, with the
  vocabulary of the four pinned files. A file whose vocabulary and tables count other
  tokens is refused with both counts (`VocabularyMismatch`).
- **Each block of the real 2B file is held alone**, scenario h35. The open point of the
  fourth part said that no block of attention of a real file was compared alone. The
  NumPy program that made the recorded values of the framing was run again on the
  pinned file, unchanged, with a watcher out of Git that keeps the state after each of
  its 24 layers. Each block of the engine receives the recorded state at its entry and
  must return the recorded state: 8.3e-6 at most under `float`, for a bound of 1e-4,
  and 2.6e-6 for the six blocks of attention.
  [HYBRID.md](../../../docs/HYBRID.md#what-was-measured) gives the table. The record
  stays out of Git with the other reference data.
- **The 1.7B file was recorded before its command was touched.** The program built
  from the last commit before this part gave 39 commands (the
  [record](../../../fixtures/hybrid/README.md#the-records-of-the-command-line) names
  that commit); the record holds their exit codes, outputs and
  diagnostics. The new program gives the same bytes. Eight first lines of diagnostics
  changed on purpose and are listed in the test: the name of the setting comes first.
  No option was removed or renamed.
- **One table, resolved once.** Contradictions come first, then requirements, then one
  pass in the order of the table. A count that is required, absent and bounded is
  reported with its bounds, which keeps `expected --context 1..=2048`. For a hybrid
  file the request is resolved after the directory is read, so a refused context shows
  the bounds of that model. No value is corrected in silence.
- **The length of a file chooses its path.** A file of the length of an admitted hybrid
  file takes the hybrid path. Anything else, a missing file included, takes the path of
  the 1.7B file, whose bounds, messages and exit codes are unchanged.
- **Admission in two steps.** The plan is counted from the directory and admitted
  against the budget before any weight is read. A generation then reads the whole file
  and holds it to its SHA-256.
- **Threads cut rows.** A product of a ternary table is cut into stripes of rows, one
  per thread, so every count of threads gives the bits of one thread. A helper that
  cannot start is left out, and every helper is joined. Without `--threads` a hybrid
  file takes the threads of the machine, four at most.
- **Three settings need a hybrid file.** `--ignore-end-of-text`, `--activation` and
  `--activation-group` are refused by name with the 1.7B file: its core takes one end
  token, and its web entry is outside this slice.
- **No conversation with a hybrid file.** The engine knows the template of the 1.7B
  file by its SHA-256 and no other. `--chat` is refused with its reason before the
  weights are read.
- **The small models get a vocabulary that a tokenizer reads, in the tests of the
  command.** The files of `hybrid_small.py` name their tokens by their numbers, and no
  tokenizer reads that: no token stands for each byte. The tests give the first 256
  tokens the byte of their number and leave every weight alone, so the tokens that a
  model chooses are still those of its records.

### Deviations and open points

- **Beyond the first scope.** The [scope](01-scope.md) left the tokenizer of these files
  and the command line to later runs; its addendum of 30 December brings them here.
- **h35 is not in the catalogue of the plan**: it waits for Jérémie's reading, as h32,
  h33 and h34 do. No code of the engine changed for it: the scenario and its test hold
  what was already computed.
- **x11 stays planned.** The chat templates of the hybrid files are not compared with
  the reference program: ChatML markers and a thinking block in the turn of the
  assistant, and reasoning instructions more in the 27B file.
- **The plan is counted before the SHA-256.** A file of an admitted length with a
  changed directory gets the plan of that directory. Holding the directory to a digest
  of its own, kept in the records of configuration, would close it.
- **The command counts the row of sums that its product does not use.** Its total is a
  little over what it allocates.
- **The scenarios came before the code; the tests of l07 to l14 came after the code
  that they hold.** The tests of the settings and of the ledger were written with it.
- **Nothing here is a speed.** With the 2B file, 23 tokens of prompt and 8 chosen
  tokens took 13 s on four threads and 38 s on one, reading and hashing the file
  included.

## Commands

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/tests/test_hybrid_reference.py
python3 scripts/check_bdd.py && python3 scripts/check_icm.py && python3 scripts/check_layout.py
# The pinned files, when they are on the machine: the head of the test lists the settings.
TACOSGPU_HYBRID_MODELS=<the folder of the files> TACOSGPU_HYBRID_REFERENCE=<what the runtime gave> \
  cargo test --release -p tacosgpu-core --test hybrid_real -- --ignored --nocapture
# Each block of the 2B file alone, with the record of its blocks.
TACOSGPU_HYBRID_MODELS=<the folder of the files> TACOSGPU_HYBRID_WITNESS=<the record> \
  cargo test --release -p tacosgpu-core --test hybrid_real -- --ignored --nocapture bdd_h35
# The fifth part.
python3 scripts/hybrid_memory.py --contexts 512,1024,2048,4096,8192 --check fixtures/hybrid/memory.tsv
cargo test -p tacosgpu-core --test settings --test hybrid_memory
cargo test -p tacosgpu-cli --test hybrid_command
TACOSGPU_BONSAI_GGUF=<the 1.7B file> \
  cargo test --release -p tacosgpu-cli --test dense_unchanged -- --ignored bdd_l15
TACOSGPU_HYBRID_MODELS=<the folder of the files> TACOSGPU_HYBRID_REFERENCE=<what the runtime gave> \
  cargo test --release -p tacosgpu-cli --test hybrid_pinned -- --ignored --nocapture
```
