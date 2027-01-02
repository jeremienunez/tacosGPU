# The tokens of a text through every block

The fifth slice of TG-005. [One token goes through one block](BLOCK.md) when its caller holds the
keys and the values of the tokens before it. This page says how these rows are kept and
bounded for a whole text, and how one call takes a token through every block.

| Function | What it does |
|---|---|
| `ModelConfiguration::cache_len` | how many values the row of a cache holds, for a context |
| `KvCache::new` | an empty cache, cut in a row of the caller |
| `KvCache::resume` | a cache taken back from the row in which it held some tokens |
| `KvCache::copy_to` | the tokens of a cache, written in another one with as many places or more |
| `KvCache::context`, `KvCache::tokens` | how many tokens the cache can hold, and how many it holds |
| `KvCache::keys`, `KvCache::values` | the keys, or the values, that one block keeps for the tokens held |
| `ModelWeights::advance` | one token through every block, in a cache |

They are in [session/](../crates/tacosgpu-core/src/session/). Nothing is allocated: the caller owns every row.

## In plain words

A model reads a text one token at a time. In each block, a token looks at the tokens
before it through what that block kept of them: one *key* and one *value* each. A
*cache* is where these keys and values are kept, for every block, for as long as the
text goes on.

The cache is not memory that the engine takes. The caller decides how long a text may
be, its *context*, asks how long the row of a cache is for that context, and lends a row
of that length. The engine cuts the cache in it. The memory of a text is known before
its first token, and it never grows.

Then there is one call per token. The token starts from its row in the table of tokens,
goes through each block in order, and the cache holds one token more. The state that
comes out is what the [scores of the output](BLOCK.md#the-scores-of-the-output) are computed from.

When the cache holds as many tokens as its context, the next token is refused, and the
refusal says why. The engine drops nothing and moves nothing to make room: what to do
with a text that is too long is the caller's decision.

## The row of a cache

In each block, one token keeps one key and one value per head of keys.

| Model | Values per token | For a context |
|---|---|---|
| small model of the tests | 512: 2 blocks, 2 heads of 64 values, a key and a value | 1,536 values for three tokens; 2,097,152 for its trained context of 4,096 |
| [pinned model](MODEL.md) | 57,344: 28 blocks, 8 heads of 128 values, a key and a value | 29,360,128 values at context 512: 117,440,512 bytes |

`cache_len` is the count of the [memory plan](MEMORY.md) in 32-bit values: four times the count is
the figure of `kv_cache_bytes`, at every context whose bytes one row can hold. It
refuses:

- a context of zero, or past the context that the model was trained for
  (`ContextOutOfRange`, with the context asked and the trained one);
- a count whose bytes no row can hold (`SizeOverflow`). A row is at most half of what
  the machine addresses, less one byte: `isize::MAX`, the longest that a slice of Rust
  can be.

Where a count is 32 bits, as in WASM32, a row holds at most 2,147,483,647 bytes:

| Context of the pinned model | Bytes of its cache | Length of the row |
|---|---|---|
| 512 | 117,440,512 | given |
| 9,362 | 2,147,418,112 | given: the last |
| 9,363 | 2,147,647,488 | refused |
| 18,724 | 4,294,836,224 | refused; the last that the plan can count |
| 18,725 and up to the trained 32,768 | more than a count holds | refused, as by the plan |

So 9,362 of the 32,768 contexts of the pinned model have a row there; S03 tries each of
them. Between 9,363 and 18,724 tokens the plan still gives a count of bytes, a figure
for a budget, and no row of a cache has it. On a 64-bit machine every context of the
pinned model has a row, and no file is known to reach the limit: that refusal is held
as WASM32 alone.

`KvCache::new` takes the configuration of a model and a row. The length of the row
states the context: it is `cache_len` for some context, to the value. A row that is
empty, that is not a whole number of tokens, or that holds more tokens than the trained
context is refused (`InvalidLength`).

What the row holds before is never read. S02 cuts a cache in a row full of values that
are no number, and in a row that the other text just used: the same words come out. A
row that held a text is cut again and starts empty.

The cache keeps the row for as long as it lives, and nobody else can write it. The
first half of the row holds the keys and the second half the values; in each half the
blocks follow one another, and in a block the tokens, in the order of the text.
`keys(block)` and `values(block)` show the rows of the tokens that the cache holds, one
row per token, and nothing past them.

### What a text of the pinned model needs at context 512

| Row | Bytes |
|---|---|
| the cache | 117,440,512 |
| the state of a token | 8,192 |
| the working row | 93,184 |
| the scores | 606,676 |

S03 holds each figure against the configuration of the pinned model. The weights come on
top: the file, 248,302,272 bytes when a program keeps it whole; so do the rows of a
[tokenizer](TOKENIZER.md). These are counts, not a measure of any program.

## One token through every block

`advance` takes the number of a token, a cache, a row for the state and a working row.

1. The state is written with the row of the token in the table of tokens.
2. The state goes through each block in order. The position of the token is the count
   of tokens that the cache holds: 0 for the first token of a text. In each block the
   token sees the tokens of the cache, and its key and its value are written after
   theirs.
3. When the last block is done, the cache holds one token more.

| Row | Values | Written |
|---|---|---|
| state | the width of the model | yes: the state after the last block |
| working row | `block_working_len` for the tokens held and one more, or more; never more than for the context | yes; what it holds afterwards means nothing |

The state and the working row may hold anything before a call: they are not read. A
working row longer than needed is taken, and its end is left alone.

A caller that lends the working row of the whole context, `block_working_len(context)`,
never lends another: 23,296 values for the pinned model at context 512. The
[scores](BLOCK.md#the-scores-of-the-output) take the same row.

The keys and the values of the tokens already held are read and never written: after
each token of S02, they are word for word what they were.

## Refusals

A token is refused for one of four reasons, looked for in this order:

| Order | Fault | Refusal |
|---|---|---|
| 1 | a cache that was cut for a model with another number of blocks, or with keys of another length, or for a longer context than the weights were trained for; a state that is not one row of the width; a working row that is too short | `InvalidLength` |
| 2 | a cache that is full | `ContextFull`, with its context |
| 3 | a token that is not in the vocabulary | `RowOutOfRange` |
| 4 | a result that leaves the 32-bit range, in any block | `NonFiniteOutput` |

Up to step 3 nothing is written: not the state, not the working row, not the row of the
cache. S04 and S05 compare all three.

At step 4 the state and the working row are to be discarded. The cache holds the tokens
that it held, word for word, and the next token goes on from there. The place of the
refused token may be partly written: in S05 the first block has written its key and its
value when the second refuses. `keys` and `values` never show that place, and the next
token writes over it.

The working row is checked for the tokens held and one more; when the cache is full, for
the context. A caller that lent the row of the context learns that the cache is full,
not that its row is short.

A full cache is not an error of the text: it is the limit that the caller chose. To go
on, the caller cuts a cache again, in the same row or in a longer one, and gives it the
tokens that it wants to keep. Nothing goes back in a cache.

## Two texts on one model

The weights are read once and are only read. Each text has its cache, in a row of its
own. Nothing is kept in the state or in the working row between two calls, so one of
each serves every text. S06 takes the tokens of two texts in turn, then in another
order, with one state and one working row: each token gives the words of its own text.

S06 supplies every token in advance. [S01](GENERATION.md) also tests generated tokens
and keeps a separate last state per session.

## The independent computation

[model_session.py](../scripts/model_session.py) takes the tokens of two texts through the two blocks of the small
model, with no code of the crate, and writes a [record](../fixtures/session/README.md): for each token and each
block, the fingerprints of its state, of its key and of its value, then its five scores,
word for word. It also counts the values of a cache for three contexts.

It computes nothing in a new way. Each step is the Python second writing of a
[block](BLOCK.md#the-independent-computation) and goes through its exact check. What the script adds is the chain: which
rows go to which step, at which position.

- The two texts are the tokens 4, 0, 2, 0 and the tokens 1, 3, 1. In each, a token
  comes twice.
- The script refuses to write a record where two states, or two keys, hold the same
  values. A value may be the row of another value in one case only: in the first block,
  for the same token. There the value of a token depends neither on its position nor on
  what it sees. S02 holds the same in Rust: same value in the first block, another key,
  another value in the second.
- The first token of the first text is the first token of the [record of the block](../fixtures/block/README.md),
  at the same position, seeing nothing: its lines hold the same words in both records.

The script takes about two and a half minutes on one core of the development machine.
[Its test](../scripts/tests/test_model_session.py) alters each line of the record, and gives the script texts and steps that
it must refuse: a text of no token, a token outside the vocabulary, a step that sees no
token before its own.

## On the real file

The Python script refuses the pinned model. What the 28 blocks give on the real file
comes from another engine, as for the [first block](BLOCK.md#on-the-real-file).

BitGPU keeps the scores of 12 tokens after its last block: 151,669 scores for each.
[session_reference.py](../scripts/session_reference.py) reads that file and the file of the tokens at the pinned revision,
each held to its length and to its SHA-256, and writes a [small record](../fixtures/bonsai-1.7b/README.md#scores-after-every-block-as-another-engine-computes-them): for each
token, its five highest scores with the tokens that they name, the size of the row of
its scores, and one score in 1,024. It refuses to write when two of the six highest
scores of a token are closer than 1/1024, a little under 0.001: the closest two are
0.0025 apart.

Scenario S08 takes the 12 tokens through every block of the whole pinned file, in a
cache of context 512, and writes the scores of each:

| What is compared | Required | Measured |
|---|---|---|
| the row of the cache | 117,440,512 bytes | equal |
| each recorded score: one in 1,024 and the five highest, for each token | within 0.0002 of ours | at most 0.0000287, among scores as large as 24 |
| our five highest scores, among the 151,669 of each token | the same tokens, in the same order | equal |
| the size of each row of scores | within 0.002 of the recorded one | at most 0.00049, among sizes between 667 and 1,521 |
| the last token, alone in the cache cut again | more than a thousand times further | 26.0 for a score and 857 for a size |

The last line shows that the comparison sees what a token saw: a token that looked at
nothing before it is that far.

The measures are those of one run on the development machine, x86-64, on 2026-12-26:
125 seconds on one core at the lowest priority, for 13 tokens and their scores. The
test needs the file of 248 megabytes, so a default test run reports it as ignored. The
[workflow of the real model](../.github/workflows/model.yml) fetches the two files of BitGPU at the pinned revision,
wants the committed record rebuilt from them, then runs S08 on x86-64 and ARM64. Both
runners print the same four distances as that run, to the last digit printed, in 15 and
23 seconds: see the [validation record](../icm/runs/s2-session/03-validation.md#s08-on-three-machines).

```sh
bash scripts/fetch_pinned_model.sh /path/to/bonsai
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_session -- --ignored
```

## What this page does not say

- No text. `advance` takes numbers of tokens. Nothing writes a conversation with the
  template of the model, joins the parts of a text that arrive apart, or puts a text
  back together from tokens: [the next slice](TEXT.md), with what the [owner's study](TOKENIZER.md#the-study-of-2026-12-26) asks of
  it. Of the four requests of that study, this slice holds one: a limit of capacity is
  reported, never worked around.
- The [greedy loop](GENERATION.md) chooses the next ID from scores in a separate step.
- Nothing goes back in a cache, and no start of a text is kept for another text. A
  cache is cut again and starts empty.
- The row of this page holds 32-bit floats. A cache in 16 bits, or in pages of 4 or of 2,
  takes another room: [the formats of the KV cache](KV_CACHE.md). No 8-bit cache.
- A cache knows two sizes of the model that it was cut for, the number of blocks and the
  length of a key, and its own context. A cache that was cut for another model with
  these two sizes, for a context that the weights were trained for, is taken, and what
  comes out means nothing. So does a cache that other weights filled.
- Three refusals are written and reached by no test, because no file gives what
  reaches them: `SizeOverflow` from `KvCache::new`, when the values of one token pass
  the largest number of the machine; `SizeOverflow` from `advance`, for a place that
  32 bits do not hold, where the context of a file is a 32-bit number; `InvalidShape`
  from `advance`, for a block that the weights would not have.
- S08 holds 12 tokens of one text, 154 scores of each, the order of the five highest
  and the size of each row, within a distance and not to the word. The distances are
  those of two engines that add in other orders. They say nothing of the distance to
  the reference runtime, which rounds to 8 bits: that comparison is TG-006.
- The record of S08 comes from the repository of another project. The workflow of the
  real model fetches two of its files at a pinned revision: if that repository goes,
  the step that rebuilds the record fails, and the committed record stays.
- The workflow of the real model starts [by hand](DEVELOPMENT.md#what-the-hosted-checks-run). A
  change of a script of the records of B07 and S08, or of a module that one imports, is
  held on the real file only once someone starts it or runs its steps on a machine.
- The Python check holds the normalization and the gated activation within their stated
  distance, not to the word, as for a block. The refusals of a token are held by Rust
  tests alone: the script computes what is accepted, and refuses a count for a context
  of zero or past the trained one.
- Nothing was measured on a phone or in a browser. About 10 seconds for one token of
  the pinned model on one core of the development machine: speed is TG-008. The bytes
  of this page are counts.
- The memory plan does not add the rows of a text by itself: the caller still states
  its scratch.

## Commands

```sh
python3 scripts/model_session.py --check fixtures/session/small_session.tsv
python3 scripts/tests/test_model_session.py
python3 scripts/tests/test_session_reference.py
cargo test --locked --offline -p tacosgpu-core --test session --test session_allocation
```
