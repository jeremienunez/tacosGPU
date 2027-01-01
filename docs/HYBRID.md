# The hybrid graph and its Python reference

The first slice of TG-013. The Ternary-Bonsai-2 files (2B, 4B, 9B) and the 2.5 27B file
hold a graph of their own: ternary tables stored in a rotated basis, and two kinds of
blocks, three recurrent blocks for one attention block. This page defines that graph and
describes the Python reference that every path of the engine is compared with. Then it
says what `tacosgpu-core` does with these files: it [reads them](#what-the-engine-reads),
[computes each block](#what-the-engine-computes), takes a text through a model
[token by token](#a-session), and is held to the reference runtime on
[the real files](#the-real-files). The core computes on the processor, one token at a
time, and the [command line](CLI.md#hybrid-files) generates text with these files.
On a graphics card, [another crate](WEBGPU.md#a-plan-followed-on-a-card) computes the
same graph, from a plan that it counts in the file. **Nothing here is a speed.**

| Script | What it does |
|---|---|
| [hybrid_ptq.py](../scripts/hybrid_ptq.py) | a ternary block and the rotation, each written twice |
| [hybrid_model.py](../scripts/hybrid_model.py) | reads a file: its keys, its tensors, its tables brought back to the plain basis |
| [hybrid_reference.py](../scripts/hybrid_reference.py) | the reference: a whole text at once, in 64-bit floats |
| [hybrid_steps.py](../scripts/hybrid_steps.py) | the second writing: token by token, on the tables as they are stored |
| [hybrid_math.py](../scripts/hybrid_math.py) | exponential, sine and power that give the same result on every machine |
| [hybrid_small.py](../scripts/hybrid_small.py) | writes the file of a small model from its settings |
| [hybrid_compare.py](../scripts/hybrid_compare.py) | the named bounds, and the comparison of states with a record |
| [hybrid_records.py](../scripts/hybrid_records.py) | writes and checks the [records](../fixtures/hybrid/README.md) |

The definitions are read in PrismML llama.cpp at `cec1602` (`ggml-quants.c`,
`models/qwen35.cpp`, `models/delta-net-base.cpp`, `llama-model.cpp`). The scripts share
no code with it, with the engine or with each other beyond the modules above, and need
Python 3.9 and nothing else.

## In plain words

A model of this family is a pile of blocks. Each block reads the row of numbers of a
token and returns a corrected row. Three blocks out of four keep a small memory that
they update at every token: they are the recurrent blocks. The fourth looks back at
every earlier token: it is an attention block. The large tables of the file hold only
three values, minus one, zero and one, with one scale for 128 of them. They are stored
turned by a fixed rotation, and the input of a product is turned the same way first.

The reference computes every state of a short text twice, by two programs that do not
work the same way. When both agree, the values are written in a record. A path of the
engine is right when its states meet the record within a stated bound.

## What a file holds

### A ternary block

PTQ1_0 is GGML type 143: 128 weights in 28 bytes. Bytes 0 to 23 hold five base-3 digits
each, bytes 24 and 25 four digits each, and bytes 26 and 27 a binary16 scale, low byte
first. Digit `n` of a byte `B`, counted from 0, is `((B × 3^n mod 256) × 3) >> 8`, and
a weight is `(digit − 1) × scale`.

The digits are laid out in three stages:

| Stage | First byte | Bytes | Digits per byte | First weight |
|---|---|---|---|---|
| 1 | 0 | 16 | 5 | 0 |
| 2 | 16 | 8 | 5 | 80 |
| 3 | 24 | 2 | 4 | 120 |

Digit `n` of byte `m` of a stage is the weight `first + bytes × n + m`. A byte is
written from its digits, the first one being the most significant, as
`ceil(v × 256 / 243)` where `v` is their base-3 number. A row of a table is a whole
number of blocks, so its width is a multiple of 128.

### The rotation

The file holds `W_f = W D H` in place of a table `W`. `D` is a row of signs, one per
column, and `H` is the normalized Walsh–Hadamard matrix by groups of `block_size`
values: `H[r, c] = (−1)^popcount(r & c) / sqrt(block_size)`. `H` is symmetric and its
own inverse, so `W = W_f H D` and

```
y = W x = W_f (H (D x))
```

A path may turn the input, signs first, and use the table as stored, or bring the table
back once. The reference does the second, the other writing the first. The keys are of
the `prism.hadamard.` family: `weight_names` lists the turned tables, `sign_widths` and
`sign_values` give one row of signs per input width.

The table of the tokens is named in `inverse_weight_names`: the row of a token is
`D (H z)` for its stored row `z`. With `version` 2 the output scores use that same
table, turned like the others (`tied_output`); with `version` 1 the file has an
`output.weight` of its own.

In a recurrent block, the table `ssm_out` may hold its columns grouped by key head
(`gdn_v_grouped`) where the graph lays the value heads side by side. With `S` values in
a head, `NK` key heads and `R` value heads for each, the stored column
`i + S × (r + R × k)` is the graph value `i + S × (k + NK × r)`.

## The graph

Block `i` is recurrent unless `(i + 1)` is a multiple of `full_attention_interval`.
With `rms(x, g) = g × x / sqrt(mean(x²) + ε)`, `silu(v) = v / (1 + e^−v)` and
`sigmoid(v) = 1 / (1 + e^−v)`:

```
a  = rms(x, attn_norm)
h  = mixer(a) + x
f  = rms(h, post_attention_norm)
x' = W_down (silu(W_gate f) × (W_up f)) + h
```

After the last block, `last = rms(x, output_norm)` and the scores are `W_out last`.

### An attention block

`attn_q` gives, for each head, `d` values of a query followed by `d` values of a gate.
`attn_k` and `attn_v` give the keys and the values of the heads that the queries share:
head `h` of the queries reads head `h // (heads / kv_heads)`.

Queries and keys are normalized head by head (`rms` with `attn_q_norm` or
`attn_k_norm`), then turned by the position `p` of their token. With `r` the number of
turned values (`rope.dimension_count`), the pair `(j, j + r/2)` turns by the angle
`p × base^(−2j / r)`:

```
out[j]       = x[j] cos − x[j + r/2] sin
out[j + r/2] = x[j] sin + x[j + r/2] cos
```

`rope.dimension_sections` can freeze some pairs at position zero: with `k` the pair
`j` modulo the sum of the sections, the pair moves when `k < 3 × sections[k mod 3]`.
For a text and the sections of these files, every pair moves. The engine reads a file
whose sections add up to the `r/2` pairs exactly, and no other.

The score of a token against an earlier token, or itself, is `q · k / sqrt(d)`. The
scores of the visible tokens become shares by a softmax, the values are mixed by those
shares, the result is multiplied by `sigmoid(gate)`, and `attn_output` gives the output
of the block. The memory of the block is the keys after their turn, and the values.

### A recurrent block

`attn_qkv` gives `m`, with `S × NK` values of queries, `S × NK` of keys and `S × NV` of
values; `attn_gate` gives `z`. Each value of `m` goes through a causal convolution with
its own taps (`ssm_conv1d`): the last `K` rows of `m` are weighted, the last tap being
on the current token, and the sum goes through `silu`. Queries and keys are then
divided, head by head, by `max(norm, ε)`.

Value head `h` works with key head `h mod NK`, and keeps a memory `M` of `S × S`
numbers. With `softplus(v) = v` over 20 and `log(1 + e^v)` under:

```
beta  = sigmoid(ssm_beta · a)
decay = exp(ssm_a × softplus(ssm_alpha · a + ssm_dt.bias))
M     = decay × M
r     = Mᵀ k
M     = M + k ⊗ (beta × (v − r))
read  = Mᵀ q / sqrt(S)
u     = rms(read, ssm_norm) × silu(z)
```

`ssm_out` gives the output of the block from the `u` of every head. The memory of the
block is the last `K − 1` rows of `m`, and every `M`.

## Activation rules

What enters a product by a ternary table depends on the path:

- `float`: the values as they are.
- `int8/<n>`: the turned input `H (D x)` is rounded by groups of `n` values. With
  `peak` the largest magnitude of a group, a value becomes
  `sign × round(|v| × 127 / peak) × peak / 127`, halves going to the even level. A group
  of zeros stays zeros. The lab kernels use `n = 32`.

The products by 32-bit tables (`ssm_alpha`, `ssm_beta`) always take the values as they
are. The two rules do not give the same states, and often not the same first choice: a
record carries its rule, and [hybrid_compare.py](../scripts/hybrid_compare.py) refuses
to hold a path under one rule against the record of the other.

### How a path is judged under `int8`

A 32-bit path does not compute the turned input of a product to the last bit of the
64-bit reference. A value that the reference finds a hair under a half step may be a
hair over it for the path: the two then round to neighbouring steps, and everything
after that product differs by more than the bound `states`. Neither is wrong.

So a path is judged stage by stage, and each stage starts from recorded values:

1. **A rounding.** From the recorded input of a product, the path turns and rounds the
   row. Each value must be the recorded one, within `states`. At a place that the
   record lists as a near tie, and only there, the neighbouring step is accepted too.
2. **What follows it.** From the recorded rounded row, the path computes up to the next
   rounding, and is held to the record within `states`, with no exception.

A rounding that differs from the record away from a listed tie is a fault. Under the
rule `float` nothing is rounded: the same stages are compared, and the whole block too,
from its input to its output.

**A whole session.** A session runs free: it starts from no recorded value, and one
rounding that goes the other way changes everything after it. So the `int8` record of a
small model also lists the near ties of its whole session, in the lines `near` that
[the records](../fixtures/hybrid/README.md#the-near-ties-of-a-session) describe. The
tests give the session a product that watches the rows. At a listed place where the
engine gave the level beside the recorded one, it counts the place and puts the recorded
level back, so that what follows is still held to the record within `states`. Away from
a listed place nothing is put back. On 30 December 2026, on Linux x86-64: of the 77
listed roundings of model a, the direct product gave one beside the record and the
product by sums none; of the 58 of model b, neither gave any.

## Tolerances

The bounds are written once, in
[tolerances.tsv](../fixtures/hybrid/tolerances.tsv). A comparison names the bound that it
uses. `scaled` divides a gap by the largest magnitude of the wanted state; `at_least`
holds a measured value from below; `within` is the half-width of a window around a
rounding tie.

| Bound | Held | Value | What it bounds | Measured |
|---|---|---|---|---|
| `two_writings` | scaled | 1e-12 | the two 64-bit writings of the reference, state by state | held at each run, the gap depends on the machine and is printed |
| `states` | scaled | 1e-4 | a 32-bit path against the record of its own activation rule, state by state | held at each run, by the Rust tests of scenarios h05 to h08, and h30 on the real files |
| `closest_tie` | at_least | 1e-9 | how far the nearest 8-bit rounding of a record stays from a tie, in steps | smallest 8.7e-07, model a, rule int8/32 |
| `first_choice` | at_least | 1e-2 | the lead of a recorded first choice over the second score | smallest 1.3e-02, model b, rule float |
| `ternary_sums` | scaled | 1e-6 | the product of a ternary table through its sums against the reference product, by what the weights weigh | held at each run, by the Rust tests of scenarios q20 and q22 |
| `rotation` | scaled | 1e-6 | a row turned in 32 bits against the Walsh-Hadamard matrix written out, by the largest value of the row | held at each run, by the Rust tests of scenarios h02 and h12 |
| `near_tie` | within | 1e-3 | how close to a tie a rounding of a record must sit for a 32-bit path to be allowed the neighbouring step, in steps | roundings listed: 6 of 4608 in the parts of model a, 77 over the session of model a, 58 over the session of model b, rule int8/32 |

- `two_writings`: both writings are in 64 bits and differ by the order of their
  operations. The second one uses the sums and the exponential of the machine on
  purpose, so its gap is not the same everywhere: on 30 December 2026, on Linux x86-64,
  4.7e-15 with Python 3.14 and 7.5e-15 with Python 3.10 and 3.11. The records come from
  the first writing alone and were the same bytes with the three versions.
- `states`: the bound for a path of the engine. On 30 December 2026, a copy of the
  second writing that rounds every stored vector to 32 bits stayed within 1.5e-6 of the
  four records, and each of the six faults of the [scenarios](../scripts/tests/hybrid.feature)
  left the bound by a factor of 10,000 at least on model a. The engine is held to it at
  each run: on the same day its largest gap was 2.6e-6 on the small models, and 1.1e-5
  against the recorded values of the real 2B file.
- `closest_tie`: the two writings differ by far less than this part of a step, so both
  round the same way. It says nothing of a 32-bit path: see the limits.
- `first_choice`: a recorded choice that a 32-bit path could lose by its rounding would
  be a poor record.
- `near_tie`: a rounding of a record that sits closer to a tie than this is listed in
  the [record of parts](../fixtures/hybrid/README.md#a-record-of-parts). There, and
  nowhere else, a 32-bit path may give the neighbouring step: its own turned row differs
  from the 64-bit one by far less than this part of a step, and by more than the
  nearest ties of the records. See [how a path is judged](#how-a-path-is-judged-under-int8).

## The small models

No file of weights is kept in Git. [models.tsv](../fixtures/hybrid/models.tsv) holds the
settings of two small models, and [hybrid_small.py](../scripts/hybrid_small.py) writes
their files, byte for byte the same on every machine: each tensor is drawn from a seed
of its own. Their weights are drawn, not trained: they prove the wiring, not a quality.

| | a | b |
|---|---|---|
| Width, feed-forward | 256, 384 | 128, 256 |
| Blocks | 3 recurrent, 1 attention | recurrent and attention in turn |
| Attention heads, shared heads, values | 4, 2, 32 | 2, 2, 64 |
| Turned values of a head | 8 | 16 |
| Recurrent heads: keys, values, size | 4, 8, 16 | 8, 8, 16 |
| Output table | its own (`version` 1) | the table of the tokens (`version` 2) |
| Rotation group | 128, half the width | 128, the width |
| `ssm_out` grouped by key head | yes | no |
| Vocabulary | 512 | 256 |

[shapes.tsv](../fixtures/hybrid/shapes.tsv) lists what a dimension must be for the GPU
kernels: widths in multiples of 128, rows of a table in multiples of 8, a vocabulary in
groups of 256. Both models meet every line with no rounded dimension.

The WebGPU prototype of the lab goes further than these rules: it writes the head of
256 values and the state of 128 of the real files in its kernels, and rounds
activations by dispatches of 512 values. The small models have widths of 128, 256 and
384. The kernels of the engine will have to read these sizes from the file and work
by blocks of 128.

## What the engine reads

`tacosgpu-core` stays `no_std`, without a dependency, an allocation or `unsafe` code.
Everything below works on rows that its caller lends.

| In the core | What it does |
|---|---|
| `Ptq1Matrix` | views the ternary tables of a file where they are; `gemv_f32` multiplies each weight by its value in 32 bits and adds the products of a row in the order of the columns, in a 64-bit sum rounded once |
| `Ptq1Matrix::gemv_sums_f32` | the same product through one table of sums per block of 128 columns, built once per input and read by every row; when the values could leave the 32-bit range it gives the row to `gemv_f32` |
| `fold_f32`, `unfold_f32`, `SignRow` | the rotation of a row, in place: signs then matrix before a rotated table, matrix then signs for the row of a token |
| `int8_groups` | the rounding of the rule `int8/<n>`: the levels of each group and its step in 64 bits, as the reference computes them |
| `HybridConfiguration` | what a file fixes, read in its directory alone |

The two products of a ternary table are held within `ternary_sums` of each other, and
a turned row within `rotation` of the matrix written out. The levels and the steps of
`int8_groups` are those of [int8_groups.tsv](../fixtures/hybrid/int8_groups.tsv), bit
for bit: a null group, a lone value, the smallest float, both ends of the range, exact
halves and drawn rows.

### The configuration

`HybridConfiguration::read` takes the directory of a file, without any weight, and
gives its figures or one refusal. A file is read whole or not at all: the defaults that
llama.cpp applies to an absent key are not reproduced.

| Key | Type | Held to |
|---|---|---|
| `general.architecture` | text | `qwen35` |
| `tokenizer.ggml.tokens` | list of texts | not empty: its length is the vocabulary |
| `qwen35.block_count`, `context_length`, `embedding_length`, `feed_forward_length` | u32 | not zero |
| `qwen35.attention.head_count`, `head_count_kv` | u32 | the second divides the first |
| `qwen35.attention.key_length`, `value_length` | u32 | equal |
| `qwen35.attention.layer_norm_rms_epsilon` | f32 | zero or more |
| `qwen35.rope.dimension_count` | u32 | even, not over `key_length` |
| `qwen35.rope.dimension_sections` | four i32 | none under zero; their sum is half `dimension_count` |
| `qwen35.rope.freq_base` | f32 | over 1 |
| `qwen35.ssm.conv_kernel`, `state_size` | u32 | not zero |
| `qwen35.ssm.group_count`, `time_step_rank` | u32 | the first divides the second |
| `qwen35.ssm.inner_size` | u32 | `state_size × time_step_rank` |
| `qwen35.full_attention_interval` | u32 | not zero |
| `prism.hadamard.version` | u32 | 1 or 2 |
| `prism.hadamard.tied_output` | truth, may be absent | true with `version` 2 and only then |
| `prism.hadamard.block_size` | u32 | a power of two that divides every width a rotated table reads |
| `prism.hadamard.transform`, `axis` | text | `normalized-sylvester-walsh-hadamard`, `input-last-dimension` |
| `prism.hadamard.sign_mode` | text | `explicit`, or `identity` for a file without the two keys of signs |
| `prism.hadamard.sign_widths` | list of i32 | each width is read by a rotated table and listed once |
| `prism.hadamard.sign_values` | list of i32 | +1 or −1, as many as the widths add up to, in their order |
| `prism.hadamard.weight_names` | list of texts | every ternary table but the table of tokens, once each |
| `prism.hadamard.inverse_weight_names` | list of texts | `token_embd.weight` alone |
| `prism.hadamard.gdn_v_grouped` | truth, may be absent | |

Any other key that starts with `qwen35.` or `prism.` is refused: the engine cannot tell
what it changes. Four widths can be read by a rotated table: the width of the model,
what an attention block mixes (`key_length × head_count`), what a recurrent block gives
(`inner_size`), and the feed-forward width. Two of them may be the same number and then
share one row of signs. A kind of block that the model does not have reads nothing.

The tensors are those of [the graph](#the-graph), and no other. A matrix is a ternary
table and gains are 32-bit floats; `ssm_conv1d`, `ssm_alpha` and `ssm_beta` are 32-bit
matrices. Block `i` must hold the tensors of its own kind: one of attention when
`i + 1` is a multiple of the interval, a recurrent one otherwise, the last blocks too
when no whole run is left for them. A model with `version` 2 has no `output.weight`.

The refusals come in this order, and the first one is given:

| Order | Refusal | When |
|---|---|---|
| 1 | `UnsupportedArchitecture` | the architecture is not `qwen35` |
| 2 | `MissingKey(key)`, `InvalidKey(key)` | a key of the model or the list of tokens is absent, of another type, or zero where the table asks for more |
| 3 | `MissingKey(key)`, `InvalidKey(key)`, `KeysDisagree(version, tied_output)`, `KeysDisagree(sign_mode, key)` | the keys of the rotation but its two lists of names, in the order of the table: one is absent or not what the table allows; the two keys of the output disagree; a file without signs holds some |
| 4 | `UnknownKey { pair }` | a key of the two families that is not read, by its place among the pairs |
| 5 | `KeysDisagree(a, b)`, `InvalidKey(dimension_count)`, `InvalidKey(freq_base)`, `SizeOverflow` | two keys of the model disagree; the turned values are an odd number; the base is not over 1; the machine cannot count a row of heads |
| 6 | `VocabularyMismatch { tokens, rows }`, `TensorMismatch { block, tensor }`, `TensorStorage { block, tensor }` | the table of tokens, or the output table of a model that has one, is as wide as the model and has another number of rows than the vocabulary has tokens: both counts are given (scenario d15); a tensor is absent or of other sizes; it is stored otherwise |
| 7 | `UnknownTensor { tensor }` | a tensor that the engine does not read, by its place among the tensors |
| 8 | `MissingKey(key)`, `InvalidKey(key)` | `inverse_weight_names`, then `weight_names`: absent, not a list of texts, not the table of tokens alone, or empty |
| 9 | `RotatedName { name }` | a rotated name that no tensor has, that is not a ternary table, that is the table of tokens, or that is listed twice, by its place in the list |
| 10 | `NotRotated { tensor }` | a ternary table that the list leaves out, by its place among the tensors |
| 11 | `KeysDisagree(block_size, key)` | the group of the rotation does not divide a width: the key of that width is named |
| 12 | `InvalidKey(sign_widths)`, `KeysDisagree(sign_widths, sign_values)`, `InvalidKey(sign_values)` | a width that no table reads or that is listed twice; signs that are not as many as the widths say; a sign that is neither +1 nor −1 |
| 13 | `SignsAbsent { block, tensor }` | a width without its signs: the first table that reads it is named |

The list of the rotated names is compared name against name, so its check grows with
the square of its length: 401 names for the largest file, and never more names than
the directory holds tensors.

### The lengths

Two lengths follow from the figures, in 32-bit values, for a context of `c` tokens.
`session_len(c)` is what a session keeps between two tokens:

```
recurrent block:  (conv_kernel − 1) × projected + time_step_rank × state_size²
attention block:  2 × keys × c
```

with `projected = 2 × state_size × group_count + inner_size` and
`keys = key_length × head_count_kv`. `working_len(c)` is the row that one block
computes in, whatever its kind:

```
width + the longest of
    feed-forward:  2 × width + 2 × feed_forward
    attention:     width + max(width, mixed) + queries + mixed + dimension_count + c + max(width, key_length)
    recurrent:     width + max(width, inner_size) + projected + 2 × inner_size + 2 × time_step_rank + max(width, state_size)
```

| Rows | What they are for |
|---|---|
| `width` | what the mixer of the block adds to the state |
| feed-forward | the state after its normalization and the gains of that normalization, then the gate of the layer and the row that it widens |
| attention | the state after its normalization, that row turned for a rotated table, the queries with their gates (`queries = 2 × mixed`), what the heads mix, the table of the position, one share per visible token, the gains of a normalization |
| recurrent | the state after its normalization, that row turned, the projection, two rows of `inner_size` (the gate of the output and what the heads give), two gates per value head, the gains of a normalization |

Only the kinds that the model has a block of are counted. The mixer of a block and its
feed-forward layer work one after the other in the same values, so the row is as long
as the longer of the two asks, after the row that carries what the mixer adds:
[the two mixers](#a-block-stage-by-stage) and the layer cut their own rows from it, and
`HybridBlock::working_len` gives the count for one kind. The output scores borrow the
first two rows of the width. A context of no token or over the trained one is refused
(`ContextOutOfRange`), and a count that no row of the machine can hold is refused too
(`SizeOverflow`): no shorter length is given in its place.

`sums_len()` is the row that the [product through sums](#what-the-engine-reads) borrows for the widest
table of the model: `PTQ1_SUMS` values for each block of 128 weights of the widest row
that a table receives.

[hybrid_configuration.py](../scripts/hybrid_configuration.py) computes the same figures
from the keys and the tensors alone, with no code of the engine, and writes them in
one [record](../fixtures/hybrid/README.md#a-record-of-configuration) per model: the two
small ones and the four pinned files, read from their own directories. The Rust tests
rebuild each directory from its record, without weights, and compare line by line.

| Model | Blocks: recurrent, attention | Width, feed-forward | `version` | Group | Context | Session, values | Working row, values |
|---|---|---|---|---|---|---|---|
| a | 3, 1 | 256, 384 | 1 | 128 | 32 | 12,544 | 1,552 |
| b | 2, 2 | 128, 256 | 2 | 128 | 32 | 22,784 | 1,168 |
| 2b | 18, 6 | 2048, 6144 | 2 | 512 | 4096 | 30,216,192 | 18,496 |
| 4b | 24, 8 | 2560, 9216 | 2 | 512 | 4096 | 80,281,600 | 28,224 |
| 9b | 24, 8 | 4096, 12288 | 1 | 4096 | 4096 | 80,281,600 | 36,864 |
| 27b | 48, 16 | 5120, 17408 | 1 | 1024 | 4096 | 173,441,024 | 50,176 |

On a 32-bit machine, the browser among them, the directory of the 27B file is refused
by the reader of GGUF files before any configuration: the file is longer than 4 GiB and
its last tensors cannot be addressed. The session of a pinned file at its trained
context of 262,144 tokens is refused there too, and that of the 4B, 9B and 27B files
on every machine is several GiB.

## What the engine computes

The core computes a block with operators that each do one thing, on rows that the
caller owns. Nothing is allocated. Those of the dense models are in
[OPERATORS.md](OPERATORS.md) and [ATTENTION.md](ATTENTION.md); the hybrid models add
the ones below, in `crates/tacosgpu-core/src/mixer`.

| Operator | What it does | How it is computed |
|---|---|---|
| `Floats` | a tensor of 32-bit floats left in place in the model file | read four bytes at a time, low byte first, when a value is used; every value is found finite once, when the view is made |
| `Floats::gemv_f32` | the product of such a tensor, as a table, by a row | 32-bit products in a 64-bit sum rounded once, as for a ternary table |
| `causal_conv_f32` | one token through the convolution of a recurrent block, and its memory | taps times values in 64 bits, one rounding, then `silu` in 32 bits; the memory drops its oldest row and takes the row that came in |
| `unit_f32` | rows divided by `max(norm, ε)` | squares summed in 64 bits, each value divided in 64 bits and rounded once; a null row stays null |
| `recurrence_rates_f32` | `beta` and `decay` of each value head, from its two gates | `beta` as `sigmoid` in 32 bits; `decay` in 64 bits, rounded once |
| `recurrence_f32` | one token through the memory of one head: the five lines of [a recurrent block](#a-recurrent-block) from `M = decay × M` to `read` | sums in 64 bits; each cell and each read rounded once |
| `silu_f32` | `x / (1 + e^-x)` | as `swiglu_f32` computes it for a second row of ones |
| `gate_f32` | a row multiplied by `sigmoid` of its gates | 32 bits |
| `int8_round_f32` | a row rounded in place under the rule `int8/<group>` | each value becomes the step that `int8_groups` gives it times the scale of its group, rounded once to 32 bits |
| `Activation::receive` | what a rotated table receives: the signs, the turn, then the rounding of the rule | `fold_f32`, then `int8_round_f32` under `Int8 { group }` and nothing under `Float` |

The gate of a recurrent block, `rms(read) × silu(z)`, is `swiglu_f32` on `z` and the
normalized read.

**The memory stays in 32 bits.** A cell of `M` is a 32-bit float, and so are `beta`,
`decay`, the taps and the rows that the memory is computed from. A write may be far
smaller than what a 16-bit float can add to a cell: scenario h22 holds one of 2⁻²⁰
beside a cell of one.

**A refusal leaves the memory as it was.** `causal_conv_f32` and `recurrence_f32`
compute every result once before they keep the first: a bad length, a bad value, or a
result that leaves the range of a 32-bit float is refused with the memory and the rows
untouched. `decay` and `beta` are shares, between zero and one, both included, and
`recurrence_f32` refuses anything else; a rate `ssm_a` over zero would make the memory
grow, and `recurrence_rates_f32` refuses it.

**Where the 32 bits show.** Against the 64-bit reference, the bound `states` is 1e-4 of
the largest value of a row. On this machine the largest gap is 1e-6 on the records of
parts of both rules, 6e-7 on one head followed over 4,096 tokens, the longest context of
the campaign of the bench, and 4e-7 on the angles, the queries, the keys and the output
of an attention at the last place of that context
([the cases](../fixtures/hybrid/README.md#the-cases-of-the-recurrence)). Under `int8/32`
the records list six roundings near a tie, of 4,608: the engine rounds all six as the
reference does. `TACOSGPU_SHOW_GAPS=1 cargo test -- --nocapture` prints every gap.

### A block, stage by stage

`Mixer` holds the configuration of a model and an activation rule. It computes what a
block adds to its state before the feed-forward layer, the `mixer(a)` of
[the graph](#the-graph), in stages. Each stage reads rows that the stage before it left
and leaves its own, so a test can run one stage alone from recorded rows: this is
[how a path is judged](#how-a-path-is-judged-under-int8). `recurrent_mix` and
`attention_mix` run every stage for one token.

The tensors of a block are views on the model file, `RecurrentWeights` and
`AttentionWeights`: nothing is copied but the gains of a normalization. The working
rows are cut once from one row of the caller, by `RecurrentRows::split` and
`AttentionRows::split`, and a stage refuses rows that were cut for another model.

A recurrent block, with the part of the [record of parts](../fixtures/hybrid/README.md#a-record-of-parts)
that each stage is held to:

| Stage | Reads | Leaves | Held to |
|---|---|---|---|
| `recurrent_enter` | the state of the token | `normed`, and `turned`: that row as `attn_qkv` and `attn_gate` receive it | `entered`, a rounding |
| `recurrent_project` | `turned`, `normed`, the memory of the convolution | `projected` after the convolution, the gates `z`, `beta` and `decay` in `rates` | `conv`, `write`, `forget` |
| `recurrent_remember` | `projected`, `rates`, `z`, the memory of the heads | what the heads give, `u` | `cells`, `gated` |
| `recurrent_leave` | `u` | `turned`: `u` in the order of the columns of `ssm_out`, as that table receives it | `left`, a rounding |
| `recurrent_output` | `turned` | what the block adds to the state | `mixer` |

A block of attention:

| Stage | Reads | Leaves | Held to |
|---|---|---|---|
| `attention_enter` | the state of the token | `normed`, and `turned`: that row as `attn_q`, `attn_k` and `attn_v` receive it | `entered`, a rounding |
| `attention_project` | `turned` | the queries of every head then the gates of every head, the keys and the values of the token | |
| `attention_turn` | the queries, the keys, the place of the token | the table of the place; the queries and the keys normalized, their first values turned | the keys of the record of states |
| `attention_attend` | the queries, the gates, the keys and the values of the visible tokens | what the heads give after their gate, and the shares of the last head | `gated` |
| `attention_leave` | what the heads give | `turned`: that row as `attn_output` receives it | `left`, a rounding |
| `attention_output` | `turned` | what the block adds to the state | `mixer` |

**What a block keeps of a text.** A recurrent block keeps the rows that its convolution
reads again, the oldest first, then the memory of each value head, the cells of a key
place one after the other: `session_len` counts them in that order. A block of attention
keeps one row of keys per token of the context, then one row of values per token.
`recurrent_mix` and `attention_mix` refuse a memory of another length before they
compute anything. The convolution takes the projection of a token only once nothing
else of its stage can be refused. Past that point an error may leave the memory of the
first heads ahead of the others: the state of that text is then to be discarded.

**A place past the context is refused.** The rows of a block of attention are cut for a
context, which the model must have; `attention_turn` and `attention_mix` refuse a place
at or past it (`RowOutOfRange`).

**What does not fit a block is refused first.** Working rows, a memory, a cache, a key,
a value or an update of another length are refused (`InvalidLength`) before the stage
writes anything, and so are rows that were cut for another model. Scenario h33 holds
each of these refusals, for a stage, for a whole block and for its feed-forward layer,
and that what the block keeps of a text is then as it was.

**The order of the heads.** Value head `v` reads the query and the key of head
`v mod NK`. When the file says that `ssm_out` holds its columns grouped by key head
(`prism.hadamard.gdn_v_grouped`), slot `r + R × k` of the row that it receives takes
head `k + NK × r`, with `R = NV / NK`. Scenario h21 marks each head and follows the
marks through both.

## A session

A session takes a text through a hybrid model one token at a time. The caller lends
every row that it uses, and nothing is allocated. The code is in
`crates/tacosgpu-core/src/hybrid_session` and `src/hybrid`.

| Item | What it does |
|---|---|
| `HybridWeights::read` | checks the directory and payloads, and gives views on the weights |
| `HybridWeights::lookup` | writes the row of a token as the first block receives it |
| `HybridWeights::block` | gives the tensors of one block, or `None` past the last |
| `HybridWeights::stops` | gives the stop tokens of the file |
| `StopTokens` | holds the tokens that end a generation, in rising order, each once |
| `HybridSession::new` | starts a text in lent rows for a context and a rule |
| `HybridSession::reset` | forgets the text and puts recurrent memories at zero |
| `HybridSession::memory` | gives the memory of one block, or `None` past the last |
| `HybridWeights::advance` and `advance_with` | takes one token through every block |
| `HybridWeights::write_last` | writes in `last` the state after the last normalization |
| `write_scores` and `write_scores_with` | writes one score for each token of the vocabulary |
| `HybridGreedy::new` / `new_with` / `new_interruptible` | reads a prompt and makes a generation |
| `HybridGreedy::step` / `step_with` / `step_interruptible` | chooses the next token and takes it through the model |
| `GreedyRequest` | the prompt, the stop tokens and the quota of a generation |
| `TableProduct` with `Direct` and `BySums` | the product of a ternary table by a row |
| `Mixer::block` | takes the state of a token through one whole block |
| `HybridBlock` | the mixer and feed-forward tensors of one block |
| `FeedForward` | the normalization gains and tables of a feed-forward layer |

### The weights are bound once

**What `read` checks.** `HybridWeights::read` checks the directory with
`HybridConfiguration::read`, then every payload: each tensor is whole, and no scale and
no 32-bit value is infinite or NaN. Its refusals come in this order: those of
`HybridConfiguration::read`; then `TensorTruncated` and `TensorNotFinite` for the first
payload at fault; then those of `StopTokens::read`. It also resolves the stop tokens,
and `stops` gives them.

The first payload at fault is the first in the order of the reader's table, not in the
order of the file: the table of tokens, the gains of the output, the output table when
the model has one of its own, then the blocks one after the other. Every tensor is
found whole before any value is read, so a tensor that is cut is named before a value
that is not finite.

The weights stay where the file holds them. The views are `tokens`, one row for each
token; `output_gains`, the gains of the normalization before the output table; `output`,
the table of output scores, which is `tokens` when the model ties the two; and the
tensors of each block through `block`. A block view is a `HybridBlock`: its mixer
weights and its `FeedForward`.

**Nothing is checked again.** `HybridWeights` can only come from `read`. A view given
afterwards reads no scale again.

### The rows of a session

**The rows.** The caller lends three rows. The first is the memory of the session,
`session_len(context)` values. The second is the state, one row of the width of the
model. The third is the working row, `working_len(context)` values, or more. The caller
also lends the scores, one for each token of the vocabulary, and, for `BySums`, a row of
sums of `sums_len()` values. `write_last` writes in `last`, one row of the width, and
borrows the start of the working row, one row of the width; `write_scores` and
`write_scores_with` borrow two rows of the width.

**The context and the rule.** The context is chosen when the session is made, and may be
any count from one to the trained context. The activation rule belongs to the session:
`HybridSession::new` takes it, `advance` reads it from the session, and `write_scores`
receives the rule of the session that gave the state.

**What the session keeps.** The memories of the blocks follow each other in the session
row, the first block first. `memory` gives what block `block` keeps: for a recurrent
block the rows that its convolution reads again, oldest first, then its square memories;
for a block of attention the keys of every token of the context, then their values. Past
the last block it gives `None`.

**What `new` and `reset` do to the rows.** Both put the memory of every recurrent block
at zero, whatever the rows held. A block of attention keeps its keys and values as they
are: none is read before a token writes it. `new` refuses an `int8` rule whose group is
zero or does not divide every row that a table of the model receives (`InvalidShape`);
a context that the model does not have, and rows whose length is not what that context
asks, are refused (`InvalidLength`).

### One token

**One token through the blocks.** `HybridWeights::advance` takes one token through every
block. `token` is the number of the token; its place is the count of tokens that the
session holds. On success, `state` holds the state of the token after the last block, the
one that `write_scores` reads, and the session holds one token more. What `state` holds
on the way in is not read. `working` is scratch: what it holds is not read, and it means
nothing afterwards. `advance_with` is the same with the product of the caller's for the
ternary tables; `advance` uses `Direct`.

The refusals come before any write, in this order:

| Refusal | Error | What it leaves |
|---|---|---|
| a session cut for a model of other figures, a state not as wide as the model, or a working row too short | `InvalidLength` | session, state and working row as they were |
| a session that a failure spoiled | that failure | session, state and working row as they were |
| a session that is full | `ContextFull`, with its context | session, state and working row as they were |
| a token that is not in the vocabulary | `RowOutOfRange` | session, state and working row as they were |

Then `lookup` writes the state of the token as the first block receives it, and the
blocks run in order.

**A failure inside a block spoils the session.** The failure leaves the memory of some
block half written. The session is spoiled with that failure and gives it to every
token until its `reset`. A value that left the 32-bit range is reported as
`NonFiniteOutput`, whichever operator met it first. The state and the working row are to
be discarded.

### The product of a table

The trait `TableProduct<'a>` is the product of a ternary table by the row that it
receives. Its method `product` takes a table, an input row and an output row, and returns
`Result<(), Error>`. A session asks for the product once for each table that a token goes
through, in the order of the graph. An implementation keeps the lengths, the refusals and
the result of `Ptq1Matrix::gemv_f32`, to the rounding that it states. It writes every row
before it returns; when it fails, the caller discards the output. Only the table borrows
the model file.

The two products of the crate are `Direct` and `BySums`. `Direct` multiplies each row of
the table by the input, one weight after the other: `Ptq1Matrix::gemv_f32`. `BySums` goes
through sums kept for each byte of digits: `Ptq1Matrix::gemv_sums_f32`. It differs from
`Direct` by the bound `ternary_sums` of `fixtures/hybrid/tolerances.tsv` at most.
`BySums::new` borrows a row of sums. The row is as long as the widest table of the model
needs, `HybridConfiguration::sums_len`, or longer. What the row holds is not read, and it
means nothing afterwards. A row of sums too short for a table is refused (`InvalidLength`)
before anything is written.

A caller may give its own product: a GPU path, or a test that watches the rows.

### Choosing the tokens

**The request and the prompt.** `HybridGreedy` reads a prompt and then chooses tokens one
at a time, each the one of highest score. `GreedyRequest` holds the prompt, the stop
tokens and the quota: `prompt`, `stops` and `limit`. `limit` is how many tokens the
generation may give at most; `stops` is a plain slice. The generation keeps the session
and the state of the last token, one row of the width of the model. `working` is the
working row of `HybridWeights::advance` for the context of the session.

`new` reads the prompt into the session, after the tokens that it holds. A stop token in
the prompt is read as any other. `new` is refused before the session changes, in this
order:

| Refusal of `new` | Error |
|---|---|
| an empty prompt, a session cut for other figures, a state not as wide as the model, or a working row too short | `InvalidLength` |
| a prompt that the session has no room for | `ContextFull`, with its context |
| a token of the prompt or a stop token that is not in the vocabulary | `RowOutOfRange` |

`new_with` is the same with the product of the caller's; `new` uses `Direct`.
`new_interruptible` asks `cancelled` before each token of the prompt, and reading stops
with `Cancelled` as soon as it says yes.

**The step.** `step` chooses the next token and takes it through the model. `scores`
receives the scores that the choice was made from, one for each token of the vocabulary.
The answers come in this order: `Limit` when the quota is spent, before any score is
computed; `Eos` when the token chosen is a stop token, which is not given; `ContextFull`
when the session has no room for the token chosen; else the token. A stop and an
arithmetic failure are final: they are given again at every call. Rows of the wrong
length are refused (`InvalidLength`) and stop nothing. `step_with` is the same with the
product of the caller's; `step` uses `Direct`.
`step_interruptible` asks `cancelled` once, after the quota and before any score; when it
says yes the generation ends with `Cancelled`.

### The tokens that end a generation

**Where the list comes from.** The stop tokens are read once, in the directory of
the file, when `HybridWeights::read` calls `StopTokens::read`. The list holds
the token that `tokenizer.ggml.eos_token_id` names and each token of
`tokenizer.ggml.tokens` that carries one of five names: `<|endoftext|>`, `<|im_end|>`,
`<|fim_pad|>`, `<|repo_name|>`, `<|file_sep|>`. The tokens are kept in rising order,
each once. A name that two tokens carry gives the last of them, as the reference runtime
does. A caller may give another list: `GreedyRequest::stops` is a plain slice.

`StopTokens::read` refuses a missing end of text or list of tokens with `MissingKey`. It
refuses an end of text that is not a 32-bit count or not a token of the vocabulary, and
a list that is not one of texts or that ends before its count, with `InvalidKey`.

Measured on 30 December 2026: PrismML llama.cpp, build 12397 (`30256a29a`), prints the
tokens at which it ends a generation when it loads a vocabulary. For each of the four
pinned files (2B, 4B, 9B, 27B), it prints the same five: 248044 (`<|endoftext|>`), 248046
(`<|im_end|>`), 248063 (`<|fim_pad|>`), 248064 (`<|repo_name|>`), 248065
(`<|file_sep|>`). The engine reads the same five from each file, and the test of the real
files holds the two lists against each other.

### What the scenarios hold

| Scenario | What it holds |
|---|---|
| `h08` | both small models: the state after each block, the memory of every block, the last normalization and the scores, under both rules and both products; the file is rebuilt byte for byte and its SHA-256 is the one in the record |
| `h09` | two texts in turn with the same weights never mix; a session reset, or made over rows that served, gives the words of a new one |
| `h10` | the refusals of a session and their order; a failure spoils it until its reset |
| `h11` | the choices of the record, and each reason to stop |
| `h25` | a prompt of one token, a prompt as long as the context, a prompt one token longer |
| `h26` | the order of the reasons to stop; each of the five names; a stop token in the prompt |
| `h27` | a cancel before the first token, in the prompt and while decoding, then the same words in the same rows |
| `h28` | no request for memory, with a counter that sees one vector |
| `h29` | the tool that names the first stage, operator and token where a path leaves a record |
| `h30` | the pinned files, when they are on the machine: see [the real files](#the-real-files) |
| `h31` | the same bits at every context |
| `h34` | a file cut short, or with a scale or a 32-bit value that is no number: the tensor is named with its block, in the order of the table |

## The real files

The four pinned files are out of Git, and so is what the reference runtime gives on
them. Scenario `h30` holds them when they are on the machine. Its test is ignored by
default, and reads where the files are, and every setting, in the environment: the head
of [hybrid_real.rs](../crates/tacosgpu-core/tests/hybrid_real.rs) lists the variables.
A file that is absent is printed as ignored, and nothing is counted as passed.

**The reference runtime** is PrismML llama.cpp 0.7.0-dev, build 12397 (`30256a29a`),
with CUDA on an NVIDIA GeForce RTX 5070 Ti Laptop GPU, started as the lab starts it:
one sequence, greedy choice, no cache of the prompt. A script outside Git asks it, for
each file, the tokens at which it ends a generation, then a continuation of a prompt of
23 tokens, with the two best candidates of each step and their log-probabilities.

**What is compared, for each file.**

1. Its size and its SHA-256, with those of its
   [record of configuration](../fixtures/hybrid/README.md).
2. The tokens that end a generation, with the list that the runtime prints.
3. The prompt and the tokens that the runtime chose, taken through every block under
   each rule, with the product by sums and a context cut for that text. At each step
   the first choice of the engine is compared with the choice of the runtime.
4. A session asked for the same tokens: it gives what step 3 gave.
5. The two rules against each other, position by position: the share of positions with
   the same first choice, and the Kullback-Leibler divergence of the scores of `float`
   from those of `int8/32`.
6. For the 2B file, the recorded values: see below.

**How a different choice is classed.** The engine and the runtime do not compute in the
same order or with the same precision, so they may choose differently where two
candidates are nearly level. A different choice is a **near tie** when the two choices
are each other's second candidate and both leads, the engine's and the runtime's, are
under a setting, 0.05 of log-probability by default. Anything else is a gap **to
explain**: the test fails once every file has been held, and describes the first gap of
each file and rule. Jérémie confirmed the value of the setting on 30 December 2026.

### What was measured

On 30 December 2026, on Linux x86-64, with the 48 tokens that the runtime chose after
the prompt:

| File | Rule | Same choice | Near tie | To explain | Largest gap of log-probability, on the two best candidates of the runtime |
|---|---|---|---|---|---|
| 2B | `float` | 48 | 0 | 0 | 0.091 |
| 2B | `int8/32` | 47 | 0 | 1 | 0.18 |
| 4B | `float` | 48 | 0 | 0 | 0.15 |
| 4B | `int8/32` | 48 | 0 | 0 | 0.20 |
| 9B | `float` | 48 | 0 | 0 | 0.072 |
| 9B | `int8/32` | 48 | 0 | 0 | 0.083 |
| 27B | `float` | 47 | 1 | 0 | 0.049 |
| 27B | `int8/32` | 48 | 0 | 0 | 0.089 |

The four files give the list of five tokens that the runtime prints. With the default
of eight tokens every choice is the runtime's, for every file and both rules.

**The two different choices.**

- 27B, `float`, step 24: the runtime chooses 1056 before 16025 by 0.016, the engine
  16025 before 1056 by 0.007. A near tie. Under `int8/32` the engine chooses 1056.
- 2B, `int8/32`, step 22: the runtime chooses 4650 before 11855 by 0.049, the engine
  11855 before 4650 by 0.068. The two choices are each other's second candidate, but
  the lead of the engine is over the setting: a gap to explain. Under `float` the engine
  chooses 4650, by 0.021 only: the rounding of the rule moves the difference between
  these two candidates by 0.089. It moves the lead of step 21 by 0.047 and the lead of
  step 40 by 0.081, without changing those choices, which the runtime makes by 0.10 and
  0.071. The measure between the two rules, below, says how often this happens.

**The recorded values of the 2B file.** The framing of the run names values recorded by
a NumPy program for the same prompt: the row of each token after the lookup, after the
first block and after the last normalization, and the scores of the last two positions.
That program rounds no activation, which is the rule `float`. They are test data, read
through `TACOSGPU_HYBRID_WITNESS`, and nothing of that program is linked or copied.

| Stage | `float`: largest gap | `int8/32`: largest gap |
|---|---|---|
| the lookup | 1.3e-6 | 1.3e-6 |
| the first block | 1.5e-6 | 1.8e-3 |
| the last normalization | 1.1e-5 | 3.0e-2 |
| the scores | 8.7e-6 | 4.1e-3 |

A gap is scaled by the largest value of the recorded row. Under `float` every stage is
within the bound `states`, 1e-4, and the test fails otherwise. Under `int8/32` the gap
tool names the first stage over the bound: the first block, a recurrent one, at the
first token. That is the rule itself, which rounds every row that a ternary table
receives; nothing is asserted on it.

**Each block of the 2B file alone.** Scenario `h35` gives every block the recorded state
at its entry, token by token, and compares the state that it returns with the recorded
one: a gap then belongs to that block and not to those before it. The record comes from
the same NumPy program, run unchanged on the pinned file. A watcher kept out of Git
keeps the state that the program normalizes at the entry of each layer, which is the
state after the layer before. That run gives the program's own recorded files again
within 3.4e-6 of their largest value.

| Blocks | How many | `float`: largest gap | `int8/32`: largest gap |
|---|---|---|---|
| recurrent | 18 | 8.3e-6, block 9 | 1.8e-3, block 0 |
| attention | 6 | 2.6e-6, block 3 | 9.8e-4, block 23 |

Under `float` each of the 24 blocks is within the bound `states`, and the test fails
otherwise; it also fails on a record where a block is missing or holds the state of
another block. With that record the walk of `h30` compares the same 24 states in order,
each block on what the blocks before it computed: 8.8e-6 at most, at block 15. What is
recorded is the state after a whole block. Inside a recurrent block of a real file, the
convolution and the recurrent state are not recorded apart: the
[small models](#a-block-stage-by-stage) compare them stage by stage.

**The two rules against each other.** The verdict uses the thresholds of two paths that
are not meant to give the same bits: at least 98.5 % of the positions with the same
first choice, and a mean divergence of 0.002 at most. Under 1,000 positions, a setting,
it is "not conclusive". The texts are those of `TACOSGPU_HYBRID_TEXTS`, each in a
session of its own; here, the 49 inputs of the lab's evaluation requests, from 18 to
195 tokens.

| File | Positions | Same first choice | Mean divergence | 99 % of the positions under | Largest | Verdict |
|---|---|---|---|---|---|---|
| 2B | 3,866 | 3,841, or 99.35 % | 1.1e-4 | 8.5e-4 | 5.0e-3 | within |
| 4B | 3,866 | 3,839, or 99.30 % | 1.8e-4 | 1.5e-3 | 7.4e-2 | within |
| 9B | 3,866 | 3,853, or 99.66 % | 1.1e-4 | 1.0e-3 | 2.8e-2 | within |
| 27B | 3,866 | 3,852, or 99.64 % | 5.6e-4 | 3.6e-3 | 0.96 | within |

A mean hides single positions: on the 27B file the two rules part by 0.96 at one
position of the 3,866, and by less than 3.6e-3 at 99 % of them. The four files took 2
minutes 30, 8, 16 and 53 minutes, on 24 threads for the first and 12 for the others.

**What this does not show.** The roadmap scenario `H01` stays planned: counting it is
the owner's decision. The engine is held to the reference runtime on 48 tokens after one
prompt, and to the recorded values of the 2B file for one prompt of 23 tokens: each
block alone, and the walk from the lookup to the scores. The 4B, 9B and 27B files have
no recorded values. And one choice of the 2B file under `int8/32` is a gap to explain at
the confirmed setting: what is written above measures it, and nothing was changed to
make it pass.

## Checked against the real program

Two writings by the same reader could share a wrong reading of the sources. On
30 December 2026 the two small files were given to PrismML llama.cpp, build `b12397`
(`30256a2`), on the processor alone, and its log-probabilities of every token after
each of the six prefixes of the text were compared with those of the reference.

| The reference computed with | Largest gap, model a | Largest gap, model b |
|---|---|---|
| the `float` rule | 0.46 | 0.30 |
| the `int8/32` rule | 0.31 | 0.12 |
| and the step of a group kept as a binary16 | 0.033 | 0.099 |
| and the keys, queries and values of the attention read as binary16 | 1.4e-6 | 2.6e-2 at the last prefix, 8.1e-7 at the five others |
| and one rounding of model b, 3.8e-5 of a step from a tie, rounded the other way | | 6.8e-7 |

That program rounds the activations of a ternary product to 8 bits by groups of 32, as
the `int8/32` rule does, but keeps the step of a group as a binary16; and its attention
reads binary16 copies of the keys and of the values, whatever the type asked for its
cache. With these two roundings reproduced, the reference gives its log-probabilities
to about one millionth at every prefix of both models. The reading of the graph, of the
ternary blocks and of the rotation, on both layouts, is therefore the one that this
program computes.

The scripts of this comparison need that binary: they stay outside Git, with the
working files of the run, and the records of this repository do not depend on them.
The `int8/32` rule keeps the exact step, as the lab kernels do: it is **not** the rule
of that program, and the two differ by the second and third lines of the table.

## Limits

- **Near ties under `int8`.** A value that sits on a half step rounds up or down on the
  last bit of its computation. A 32-bit path is not the 64-bit reference: in the
  comparison above, one rounding out of about 24,000 went the other way and moved the
  log-probabilities by 0.026. The nearest ties of the records are 8.7e-7 and 6.8e-6 of
  a step away, closer than a 32-bit path can tell. Such a path cannot be held against
  an `int8` record by the bound `states` alone:
  [how a path is judged](#how-a-path-is-judged-under-int8) says how its near ties are
  settled. The `float` records have no such limit.
- **Processor and GPU under `int8`.** For the same reason, two paths give the same bits
  only if they compute the turned input in the same order.
- **Stricter than the real program.** The engine refuses files that llama.cpp loads:
  lists of signs stored as unsigned numbers, sections of positions that add up to less
  than the turned pairs, a ternary table left out of the rotated names, a table of
  tokens that is not rotated, a file without the keys of the rotation. None of the four
  pinned files is one of them.
- **Not computed.** Images, the extra blocks of multi-token prediction
  (`nextn_predict_layers`), a scaled rotary base, a list of recurrent blocks given by
  the file, and tensors of scales or biases other than `ssm_dt.bias`: a file that asks
  for one of them is refused, not guessed.
- **No conversation yet.** The chat templates of these files are not compared with the
  reference program: the [command line](CLI.md#hybrid-files) refuses `--chat` for them
  and takes plain text or token IDs.
- **Short texts.** A record covers six tokens and three generated ones. It proves each
  formula and each memory, not a long context. [The real files](#the-real-files) are
  taken through longer texts.
