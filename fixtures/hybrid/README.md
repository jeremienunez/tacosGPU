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
| [int8_groups.tsv](int8_groups.tsv) | script | groups of values rounded to 8 bits, with their levels and their steps |
| `parts_a_float.tsv`, `parts_a_int8.tsv` | script | what enters and leaves each operator of two blocks of model `a`, per activation rule |
| [recurrence_cases.tsv](recurrence_cases.tsv) | script | cases of the recurrence: rates at their extremes, a small write, a long sequence |
| [attention_cases.tsv](attention_cases.tsv) | script | a case of the attention: one token at the last place of the longest context |
| `configuration_a.tsv`, `configuration_b.tsv` | script | what the directory of each small model fixes |
| `configuration_2b.tsv`, `configuration_4b.tsv`, `configuration_9b.tsv`, `configuration_27b.tsv` | script, from the real file | the same for the four pinned files |
| [memory.tsv](memory.tsv) | script | the bytes that each pinned file and a session of each offered context fix |
| [gpu_plan.tsv](gpu_plan.tsv) | script, from the configuration records | what each pinned file, the two small models and the pinned 1.7B ask of a graphics card. [GPU_PLAN.md](GPU_PLAN.md) describes its lines |
| [gpu_batch.tsv](gpu_batch.tsv) | script, from the configuration records and what it copies of the shaders | what reading known tokens by batches asks of a card beyond that plan. [GPU_BATCH.md](GPU_BATCH.md) describes its lines |
| [settings_defaults.tsv](settings_defaults.tsv) | hand | what stood for each setting of the command line before the table of settings |
| [dense_commands.tsv](dense_commands.tsv) | Rust test, from the program of before | what 39 commands gave with the pinned 1.7B file |

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/hybrid_records.py --write fixtures/hybrid
python3 scripts/hybrid_small.py a /tmp/a.gguf
python3 scripts/hybrid_configuration.py 2b Ternary-Bonsai-2-2B-PTQ1_0.gguf fixtures/hybrid
```

`--check` computes every written file again, about seven seconds on a laptop, and
refuses the first one that differs, with its first different line. It also prints the
largest gap of the two writings on the machine that runs it: that gap is held under
its bound everywhere, but it is not the same number everywhere, so no file holds it. It
then reads every `configuration_*.tsv` of the directory, the four pinned ones too, and
refuses a record whose second part no longer follows from its first. Do not edit a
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
| `near` | name of a rounded row, how many of its roundings are near ties, then each as `place:level`, or `-` |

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

## A record of rounded groups

[int8_groups.tsv](int8_groups.tsv) holds what the rule `int8/<n>` gives on chosen rows:
a null group, a lone value, the smallest float, both ends of the range, exact halves
and drawn rows. Its fields are the name of the case, the size of a group, the values as
32-bit words, the level of each value between −127 and 127, and the step of each group
as a 64-bit word. The Rust test of scenario q23 holds the core to these levels and
steps, bit for bit.

### The near ties of a session

Under `int8` every row that a ternary table receives is rounded. A line `near` names one
of these rows and lists its roundings that sit closer to a tie than the bound
`near_tie`, over the tokens of the text and then the generated ones:

| Row | What is rounded |
|---|---|
| `entered.<b>` | the normalized state of block `b`, as its first tables receive it |
| `left.<b>` | what the heads of block `b` give, as its output table receives it |
| `fed.<b>` | the state after the mixer, normalized, as the two first tables of the feed-forward layer receive it |
| `widened.<b>` | the gated row of the feed-forward layer, as its last table receives it |
| `scored` | the state after the last normalization, as the output table receives it |

A `place` counts the values of the row through the tokens, from zero: token `t` of a row
of `w` values starts at `t × w`. The `level` is the whole number of steps that the
reference gave, with the sign of the value, from −127 to 127. A session of the engine is
held to these levels: at a listed place it may give the level beside the recorded one,
and the judge then puts the recorded level back, so that what follows is still judged
by the record. Under `float` nothing is rounded and a record has no such line.

## A record of parts

A record of states says what each block gives. A record of parts says what happens
inside the first recurrent block and the first block of attention of a model, for every
token of the same text: the engine is held to it operator by operator.
[hybrid_parts.py](../../scripts/hybrid_parts.py) takes the values from the token-by-token
writing, in the very run whose states agree with the first writing. The lines `model`,
`activation` and `text` are those of a record of states.

| Line | Fields |
|---|---|
| `part` | name, number of values, the values as in a record of states |
| `ties` | name of a rounded part, how many of its roundings are near ties, their places in the part, or `-` |

With `r` the first recurrent block, `t` the first block of attention, and one row per
token:

| Part | Values of a row |
|---|---|
| `entered.<r>`, `entered.<t>` | the normalized state of the block, turned, and rounded under `int8`: what its first tables receive |
| `mixed.<r>` | what the convolution receives |
| `conv.<r>` | what the convolution gives, after its activation: the queries, the keys, then the values of the heads |
| `write.<r>`, `forget.<r>` | the write weight and the decay of each value head |
| `cells.<r>.<h>` | the memory of value head `h` after the token, by key then value; two heads that read the same key head |
| `read.<r>` | what each value head reads in its memory |
| `gated.<r>`, `gated.<t>` | what the heads give after their gate, in the order of the graph |
| `left.<r>`, `left.<t>` | that row as the output table receives it: in the order of its columns, turned, and rounded under `int8` |
| `mixer.<r>`, `mixer.<t>` | what the output table gives: what the block adds to the state |

A place of a line `ties` counts the values of its part from zero. A rounding is listed
when its level, before rounding, is closer to a half than the bound `near_tie`. Under
`float` nothing is rounded and every list is empty. The
[hybrid page](../../docs/HYBRID.md#how-a-path-is-judged-under-int8) says how these lists
are used.

## The cases of the recurrence

[recurrence_cases.tsv](recurrence_cases.tsv) is written by
[hybrid_recurrence_cases.py](../../scripts/hybrid_recurrence_cases.py), in 64 bits. A value
is a 32-bit word in hexadecimal.

| Line | Fields |
|---|---|
| `write` | a gate, then its write weight |
| `forget` | a gate, a bias, a rate, then the decay |
| `width` | values of a head, the place of a cell, the memory, the key, the value, then the memory after one token with a decay and a write weight of one: the cell changes by less than a binary16 can hold |
| `long` | what is drawn: `size=` values of a head, `epsilon=`, `tokens=`, `seed=`, `step=`, then the two bounds of each drawn row |
| `read` | a number of tokens, then what the last of them reads |
| `memory` | the number of tokens, then the memory after the last one |

The gates of `write` and `forget` are null, tiny, of a few units, on both sides of the
threshold of 20 past which the reference adds the gate itself, and as large as a 32-bit
float goes. The
case `long` has as many tokens as the longest context of the
[campaign of the bench](../../research/hybrid/bench/campaign.json). Row `n` of what is
drawn, counted from 0 in the order of the line, comes from the seed `seed + step × n`
with the xorshift32 of [operator_float32.py](../../scripts/operator_float32.py): the
queries, the keys and the values of every token, then one decay and one write weight
per token. Queries and keys are brought to length one before the memory reads them.

## The case of the attention

[attention_cases.tsv](attention_cases.tsv) is written by
[hybrid_attention_cases.py](../../scripts/hybrid_attention_cases.py), in 64 bits. One
token goes through the attention at the last place of the longest context of the
[campaign of the bench](../../research/hybrid/bench/campaign.json), with a cache that
lacks only that place.

| Line | Fields |
|---|---|
| `last` | the figures of the attention of model `a`, `tokens=`, `seed=`, `step=`, then the two bounds of each drawn row |
| `angle` | number of values, then the table of the place: a cosine then a sine for each pair of a head that turns |
| `query` | the queries of the token, normalized and turned, head after head |
| `key` | the keys of the token as the cache stores them: normalized and turned |
| `output` | what the heads give after their gate |

Row `n` of what is drawn, counted from 0 in the order of the line `last`, comes from the
seed `seed + step × n`, as for the cases of the recurrence: the queries and the gates of
the token, its keys and its values, the gains of the queries and of the keys, then the
keys and the values of every earlier token as a session would have stored them, the
keys already normalized and turned.

## A record of configuration

A record has two parts. The first is what the directory of a file holds, the second
what a reader must find in it. [hybrid_directory.py](../../scripts/hybrid_directory.py)
writes the first from the start of a file, without reading a weight;
[hybrid_configuration.py](../../scripts/hybrid_configuration.py) computes the second
from the first alone. A record is therefore checked without its file, and a pinned
file of several GiB is needed only to write its record once.

| Line of the first part | Fields |
|---|---|
| `file` | name of the model, size of its file in bytes, its SHA-256 |
| `key` | name, type, value: every key of the `qwen35.` and `prism.` families, the architecture, and the tokens as their number alone (`COUNT`) |
| `tensor` | name, `F32` or `PTQ1_0`, its sizes joined by `x`, in the order of the file |

A value is written by its type: `UINT32` in digits, `FLOAT32` as the eight hexadecimal
digits of its word, `BOOL` as `true` or `false`, `STRING` as it is, `INT32S` and
`STRINGS` as a list separated by commas. The signs are too many for that: `SIGNS` is
their number, a colon, then one bit per sign in hexadecimal, set for −1, the last
sign in the lowest bit.

| Line of the second part | Fields |
|---|---|
| `figures` | blocks, width, feed-forward width, vocabulary, trained context |
| `epsilon` | the word of the epsilon of the normalizations |
| `attention` | heads, shared heads, values of a head, then the lengths of the queries with their gates, of the keys, and of what the heads mix |
| `recurrent` | kernel of the convolution, values of a head, key heads, value heads, then the lengths of the projection and of what the heads give |
| `kinds` | the interval, then one letter per block: `R` recurrent, `A` attention |
| `positions` | turned values of a head, the word of the base, the sections, the number of pairs that move |
| `table` | a position, then the fingerprint of its table of cosines and sines: positions 0, 1, 2 and the last of the trained context |
| `rotation` | version, whether the output is the table of tokens, the group, the grouped order, the number of rotated names, the number of inverse names |
| `signs` | a role, its width, the fingerprint of its row of signs: `embedding`, `mixed`, `inner`, `feed_forward` |
| `output` | the name of the table that gives the scores |
| `lengths` | a context, then what a session keeps and the working row, in 32-bit values: contexts 1, 4,096 or the trained one if it is shorter, and the trained one |
| `census` | the number of tensors |

A fingerprint is the 64-bit FNV-1a of
[operator_float32.py](../../scripts/operator_float32.py), one step per 32-bit word. The
[hybrid page](../../docs/HYBRID.md#the-lengths) gives the formula of the lengths.

The Rust tests of [hybrid_configuration.rs](../../crates/tacosgpu-core/tests/hybrid_configuration.rs)
rebuild a directory from the first part, with no weight behind it, read its
configuration and compare it with the second part, line by line.

The sections of the positions of the two small models were `11,11,10,0`, those of the
real files, for heads of 8 and 16 turned values. They are now `2,1,1,0` and `3,3,2,0`,
which cover their 4 and 8 pairs exactly, as the engine requires. Every pair moved
before and moves now: the four records of states changed by the checksum of their
model alone.

## What the script checks before writing

For each model and each rule, the states are computed twice: by
[hybrid_reference.py](../../scripts/hybrid_reference.py), on the whole text and on tables
brought back to the plain basis, and by [hybrid_steps.py](../../scripts/hybrid_steps.py),
token by token on the tables as stored. The two must agree within `two_writings`, state
by state, and choose the same generated tokens. No recorded choice may lead by less
than `first_choice`, and under `int8` no rounding may sit closer to a tie than
`closest_tie`. A record that fails one of these is not written.

## The records of the tokenizer

Six records hold the tokenizer of the hybrid files. They keep the lines and fields of
the records of the [first vocabulary](../tokenizer/README.md): fields separated by tabs,
`#` at the start of a comment; a vocabulary with `key`, `list`, `token` and `merge`
lines; a record of tokens with `vocabulary`, `count` and `tokens` lines, the last with
the name of a text, the reading of the markers, the bytes in hexadecimal, the number of
tokens and the tokens. Do not edit a written record by hand.

| File | What it holds | Written by |
|---|---|---|
| [small_vocabulary.tsv](small_vocabulary.tsv) | the small vocabulary of the hybrid cut: `pre = qwen35`, a first token named by `bos_token_id`, five more merges that tell a mark from another character and three unused tokens; 339 tokens, 77 merges | hand |
| [small_texts.json](small_texts.json) | 37 texts written for it | hand |
| [small_tokens.tsv](small_tokens.tsv) | those 37 texts, read three ways | [reference_tokens.py](../../scripts/reference_tokens.py), from `llama-tokenize` of the reference runtime of the hybrid files |
| [shared_tokens.tsv](shared_tokens.tsv) | the 111 texts of [small_texts.json of the first vocabulary](../tokenizer/small_texts.json) with the hybrid vocabulary; exactly three of them change against [the first record](../tokenizer/small_tokens.tsv): `mark-after-letter`, `mark-between-letters`, `contraction-long-s` | [reference_tokens.py](../../scripts/reference_tokens.py), from `llama-tokenize` of the reference runtime of the hybrid files |
| [real_tokens.tsv](real_tokens.tsv) | the 37 texts with the real 2B file, read two ways | [reference_tokens.py](../../scripts/reference_tokens.py), from `llama-tokenize` of the reference runtime of the hybrid files |
| [conversation_tokens.tsv](conversation_tokens.tsv) | 60 [conversations with thinking](../text/README.md#conversations-with-thinking) with the chat templates and the vocabulary of the four real files | [reference_thinking.py](../../scripts/reference_thinking.py), from `reference_chat` built with the reference runtime of the hybrid files |
| [character_marks.tsv](character_marks.tsv) | the combining marks, from the source of the reference runtime | [reference_marks.py](../../scripts/reference_marks.py) |

The three ways to read the markers of a text are those of the first vocabulary:
`special` gives every marker as a token, `plain` gives the user-defined markers only,
and `text` gives none. A text with no byte and a list with no token are written `-`.
The record of the real file starts with a `model` line in place of the `vocabulary`
line: the name of the file, its bytes and its SHA-256; it has no `text` reading. The
script writes the same first comment in every record of tokens, "llama.cpp, at the
pinned revision": for these records the program is the one of the reference runtime
of the hybrid files, the build that [HYBRID.md](../../docs/HYBRID.md) names.

The record of the marks keeps the lines of the
[record of classes](../tokenizer/README.md#classes-of-characters): a `source` line, a
`count` line and one line per run of code points.
[reference_marks.py](../../scripts/reference_marks.py) has two forms:
`--from <source> --write|--check <record>` writes or checks `character_marks.tsv` from
the source file `src/unicode-data.cpp` of the reference runtime, 312,975 bytes at its
pinned revision; `--table --write|--check` writes or checks the binary table of marks,
`crates/tacosgpu-core/src/tokenizer/mark_table.bin`, from that record. That table holds
310 runs, 2,450 code points, 1,240 bytes.

## A record of memory

[memory.tsv](memory.tsv) holds the bytes that each pinned hybrid file and a session of
each offered context fix, item by item. [hybrid_memory.py](../../scripts/hybrid_memory.py)
computes it from the first part of the four pinned
[records of configuration](#a-record-of-configuration) alone, their `key` and `tensor`
lines, without a model file and without the engine.

```sh
python3 scripts/hybrid_memory.py --contexts 512,1024,2048,4096,8192 --check fixtures/hybrid/memory.tsv
python3 scripts/hybrid_memory.py --contexts 512,1024,2048,4096,8192 --write fixtures/hybrid/memory.tsv
```

`--check` exits 1 and names the first line that differs. The contexts are those that
the table of settings offers: the Rust test refuses a record written for others.

| Line | Fields |
|---|---|
| `contexts` | the offered contexts, separated by commas |
| `plan` | a model, a context, then the bytes of `weights`, `scales`, `logits`, `attention_cache`, `convolution`, `recurrent` and `working` |

`weights` and `scales` are the payload of the tensors: a PTQ1_0 row is a whole number
of blocks of 128 weights, 28 bytes a block, of which the last two are the scale.
`logits` is one row of scores, four bytes per token. `attention_cache` counts the
attention blocks only and follows the context; `convolution` and `recurrent` count the
recurrent blocks and do not. `working` is the working row and the sums of a product
through sums, four bytes a value. The tokenizer is left out: a record of configuration
keeps the tokens as their count alone.

## The records of the command line

[settings_defaults.tsv](settings_defaults.tsv) is written by hand: one line per setting
that the command line knew before the table of settings, with what stood when it was
not given: `required`, `absent` or `off`. `bdd_n04_defaults` holds the table to it: a
new setting may be added, and a request that gives what was required finds every other
value as it stood. Two settings are required no more, `context` and `max-new-tokens`:
the model file answers for them, and `bdd_n13_file_gives_context` holds that answer.

[dense_commands.tsv](dense_commands.tsv) holds what the program of before gave for 39
commands with the pinned 1.7B file. That program is built from the last commit before
the hybrid files were admitted, named here by its subject, which a rebase keeps:
`feat(hybrid): refuse a file whose vocabulary and tables count other tokens, with both
counts`. One `gave` line per command: its name, its exit code, then
its standard output and its diagnostic in hexadecimal digits (`-` for nothing). The
commands are the list `CASES` of
[dense_unchanged.rs](../../crates/tacosgpu-cli/tests/dense_unchanged.rs); its test
`record_before` wrote the record and `bdd_l15_dense_unchanged` plays it again on the
program under test. `bdd_l18_dense_same_output` holds the commands that were refused for
what the file answers now: no context, no quota, and a context above the bound that the
program of before wrote. The head of that file lists the variables that they read, and the
eight first lines of diagnostics that changed on purpose.

```sh
TACOSGPU_BONSAI_GGUF=/path/outside/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release -p tacosgpu-cli --test dense_unchanged -- --ignored bdd_l15 bdd_l18
```
