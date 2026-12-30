# The hybrid graph and its Python reference

The first slice of TG-013. The Ternary-Bonsai-2 files (2B, 4B, 9B) and the 2.5 27B file
hold a graph that `tacosgpu-core` does not compute yet: ternary tables stored in a
rotated basis, and two kinds of blocks, three recurrent blocks for one attention block.
This page defines that graph and describes the Python reference that every later path
of the engine is compared with. **No Rust code computes this graph yet: nothing here is
a result of the engine.**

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
For a text and the sections of these files, every pair moves.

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

## Tolerances

The bounds are written once, in
[tolerances.tsv](../fixtures/hybrid/tolerances.tsv). A comparison names the bound that it
uses. `scaled` divides a gap by the largest magnitude of the wanted state; `at_least`
holds a measured value from below.

| Bound | Held | Value | What it bounds | Measured |
|---|---|---|---|---|
| `two_writings` | scaled | 1e-12 | the two 64-bit writings of the reference, state by state | held at each run, the gap depends on the machine and is printed |
| `states` | scaled | 1e-4 | a 32-bit path against the record of its own activation rule, state by state | not measured, no 32-bit path yet |
| `closest_tie` | at_least | 1e-9 | how far the nearest 8-bit rounding of a record stays from a tie, in steps | smallest 8.7e-07, model a, rule int8/32 |
| `first_choice` | at_least | 1e-2 | the lead of a recorded first choice over the second score | smallest 1.3e-02, model b, rule float |
| `ternary_sums` | scaled | 1e-6 | the product of a ternary table through its sums against the reference product, by what the weights weigh | held at each run, by the Rust tests of scenarios q20 and q22 |
| `rotation` | scaled | 1e-6 | a row turned in 32 bits against the Walsh-Hadamard matrix written out, by the largest value of the row | held at each run, by the Rust tests of scenarios h02 and h12 |

- `two_writings`: both writings are in 64 bits and differ by the order of their
  operations. The second one uses the sums and the exponential of the machine on
  purpose, so its gap is not the same everywhere: on 30 December 2026, on Linux x86-64,
  4.7e-15 with Python 3.14 and 7.5e-15 with Python 3.10 and 3.11. The records come from
  the first writing alone and were the same bytes with the three versions.
- `states`: the bound for a path of the engine. On 30 December 2026, a copy of the
  second writing that rounds every stored vector to 32 bits stayed within 1.5e-6 of the
  four records, and each of the six faults of the [scenarios](../scripts/tests/hybrid.feature)
  left the bound by a factor of 10,000 at least on model a.
- `closest_tie`: the two writings differ by far less than this part of a step, so both
  round the same way. It says nothing of a 32-bit path: see the limits.
- `first_choice`: a recorded choice that a 32-bit path could lose by its rounding would
  be a poor record.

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
  an `int8` record by the bound `states` alone: how its near ties are settled is to be
  decided with the first 32-bit path. The `float` records have no such limit.
- **Processor and GPU under `int8`.** For the same reason, two paths give the same bits
  only if they compute the turned input in the same order.
- **Not computed.** Images, the extra blocks of multi-token prediction
  (`nextn_predict_layers`), a scaled rotary base, a list of recurrent blocks given by
  the file, and tensors of scales or biases other than `ssm_dt.bias`: a file that asks
  for one of them is refused, not guessed.
- **Short texts.** A record covers six tokens and three generated ones. It proves each
  formula and each memory, not a long context.
