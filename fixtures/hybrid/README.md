# Small hybrid models and the records of their states

These files are what a path of the engine is compared with on the hybrid graph of
TG-013. The [hybrid page](../../docs/HYBRID.md) defines the graph, the activation rules
and the bounds. Everything here is written or checked by Python scripts that share no
code with the Rust crate. No file of weights is kept: a model is rebuilt from its
settings.

| File | Kept by | What it holds |
|---|---|---|
| [models.tsv](models.tsv) | hand | the settings of the two small models, `a` and `b` |
| [tolerances.tsv](tolerances.tsv) | hand | the named bounds: the only place where they are written |
| [shapes.tsv](shapes.tsv) | hand | what a dimension must be for the GPU kernels |
| `a_float.tsv`, `a_int8.tsv`, `b_float.tsv`, `b_int8.tsv` | script | one record per model and per activation rule |
| [observed.tsv](observed.tsv) | script | for each bound, what the script measured and where, or why it has no measure |

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/hybrid_records.py --write fixtures/hybrid
python3 scripts/hybrid_small.py a /tmp/a.gguf
```

`--check` computes every written file again, about seven seconds on a laptop, and
refuses the first one that differs, with its first different line. It also prints the
largest gap of the two writings on the machine that runs it: that gap is held under
its bound everywhere, but it is not the same number everywhere, so no file holds it. Do not edit a
written file by hand. [test_hybrid_reference.py](../../scripts/tests/test_hybrid_reference.py)
holds the six scenarios of [hybrid.feature](../../scripts/tests/hybrid.feature).

## A small model

Fields of [models.tsv](models.tsv) are separated by tabs: model, setting, value. A
value is a whole number, a list of whole numbers, `true` or `false`, or the eight
hexadecimal digits of a 32-bit word: the seed, the base of the positions and the
epsilon. `text` is the tokens of the recorded text and `generated` the number of tokens
chosen after it.

[hybrid_small.py](../../scripts/hybrid_small.py) writes a GGUF v3 file with the keys of
the pinned Ternary-Bonsai files and its tensors in a fixed order: `output.weight` when
the model has one, `output_norm.weight`, `token_embd.weight`, then the tensors of each
block by name. Tensor number `p`, counted from 1, is drawn from the seed
`seed + 0x9E3779B9 × p` on 32 bits, with the xorshift32 of
[operator_float32.py](../../scripts/operator_float32.py):

- a ternary table, block by block: 128 draws give the digits, `draw mod 3 − 1`, and one
  more gives the ten low bits of a binary16 scale between 1/16 and 1/8;
- a 32-bit tensor: values between two bounds chosen by the end of its name, written in
  the script.

The signs of the rotation are drawn from `seed xor 0x85EBCA6B`, one bit per column, for
each input width in rising order. The tokenizer keys are the least that llama.cpp needs
to load the file: the tokens are the numbers `0` to the size of the vocabulary less
one, written in digits.

## A record

A line that starts with `#` is a comment. Fields are separated by tabs.

| Line | Fields |
|---|---|
| `model` | name, `bytes=` the size of its file, `sha256=` its checksum |
| `activation` | the activation rule: `float` or `int8/32` |
| `text` | the tokens of the text |
| `state` | name, number of values, the values |
| `choices` | the first choice after each token of the text |
| `generated` | the tokens chosen one after the other from the end of the text |
| `smallest_lead` | the smallest lead of a choice over the second score, as a value |

A value is the 32-bit float nearest to the 64-bit result, written as eight hexadecimal
digits, high byte first; the values of a state follow each other with no separator.
With `T` tokens in the text, the states are, in this order:

| State | Values |
|---|---|
| `lookup` | `T` rows of the width: the rows of the tokens |
| `block.<i>` | `T` rows of the width: the output of block `i` |
| `last` | `T` rows of the width: after the last normalization |
| `scores` | `T` rows of the vocabulary |
| `memory.<i>.convolution` | recurrent block `i`: its last rows before the convolution, oldest first |
| `memory.<i>.recurrence` | recurrent block `i`: the memory of each value head, row by row |
| `memory.<i>.keys` | attention block `i`: `T` rows of keys, normalized and turned, head by head |
| `memory.<i>.values` | attention block `i`: `T` rows of values, head by head |

The memories are those after the last token of the text.

## What the script checks before writing

For each model and each rule, the states are computed twice: by
[hybrid_reference.py](../../scripts/hybrid_reference.py), on the whole text and on tables
brought back to the plain basis, and by [hybrid_steps.py](../../scripts/hybrid_steps.py),
token by token on the tables as stored. The two must agree within `two_writings`, state
by state, and choose the same generated tokens. No recorded choice may lead by less
than `first_choice`, and under `int8` no rounding may sit closer to a tie than
`closest_tie`. A record that fails one of these is not written.
