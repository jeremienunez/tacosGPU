# TG-005 — fifth slice: the tokens of a text through every block

## Requirements and baseline

The [TODO](../../../TODO.md) lists what is left of TG-005 as "bounded KV cache, session and sampler".
This slice is the first part: the keys and the values of the tokens of a text, kept in
a row whose length is known before anything is lent, and one call that takes a token
through every block. The [PO](../../../docs/PO.md) asks for a contiguous and bounded cache first (ADR-004),
for a limit of context that is handled and not met by accident, for memory that is
known before loading (US-02, US-07, NFR-03) and for calculations that can be trusted
(US-04).

Baseline `fbc3634`, `main` after [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26), green CI
([52010905648](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905648), on the real model [52010905753](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905753), against llama.cpp [52010905576](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905576)). The crate has every
part and nothing that holds a text:

- [one token through one block](../../../docs/BLOCK.md): the caller gives the position of the token, one row
  of keys and one of values per token that it sees, and a working row. The tests chain
  two blocks by hand;
- the [scores of the output](../../../docs/BLOCK.md#the-scores-of-the-output), from the state of a token after the last block;
- the [memory plan](../../../docs/MEMORY.md), which counts the bytes of a cache for a context from the directory
  alone: 117,440,512 bytes for the pinned model at context 512, in 32-bit values. No
  code lends or fills such a cache;
- the [tokenizer](../../../docs/TOKENIZER.md), which gives the tokens of a text.

The delivery record of the tokenizer named this slice as its [next action](../s2-tokenizer/04-delivery.md).

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md), the pages
  of the [block](../../../docs/BLOCK.md), the [configuration](../../../docs/CONFIGURATION.md), the [weights](../../../docs/WEIGHTS.md), the [memory plan](../../../docs/MEMORY.md) and the
  [reference run](../../../docs/REFERENCE.md).
- The [record of the small model](../../../fixtures/configuration/small_model.tsv), of its [weights](../../../fixtures/weights/small_weights.tsv) and of its [block](../../../fixtures/block/small_block.tsv): 2
  blocks, a width of 256, 2 heads of keys of 64 values, 5 tokens, a trained context of
  4,096. One token keeps 128 values of keys and 128 of values in each block: 512 values
  for the two blocks.
- The Python second writing of a block, [block_mirror.py](../../../scripts/block_mirror.py), and its exact check,
  [block_exact.py](../../../scripts/block_exact.py). Measured on 2026-12-26 on one core at the lowest priority, under
  Python 3.9.25: one token through one block takes about 1.2 seconds in the mirror and
  between 8 and 9 in the exact check.
- Tried the same day with a throwaway script made of these mirrors: the tokens 4, 0, 2,
  0 and the tokens 1, 3, 1, at the positions 0, 1, 2 and so on, go through the two
  blocks of the small model without a refusal. Of the 42 results, states, keys and
  values, 40 are different rows: in the first block the value of a token does not
  depend on where the token is nor on what it sees, so a token that comes twice has
  the same value there twice.
- The reference computation of [BitGPU](https://github.com/stfurkan/bitgpu) at the revision that the [block page](../../../docs/BLOCK.md#on-the-real-file)
  pins: `logits.bin`, 7,280,112 bytes, SHA-256 `e01842bb…48be6fec7`, the 151,669 scores
  of each of its 12 tokens. Read the same day: among the six highest scores of each
  token, two neighbours are never closer than 0.0025.
- A measure made once on 2026-12-26, by a throwaway program, with the tests chaining
  the blocks by hand: the 12 tokens through the 28 blocks of the pinned file, each
  score within 0.00004 of the one of BitGPU; 117 seconds on one core at the lowest
  priority.
- The owner's study of the cut of Unicode text, of 2026-12-26: what it asks of the
  consumer of the tokenizer.

## Scope

One slice: the tokens of a text, given as numbers, through every block of a model,
each seeing those before it. `no_std`, without allocation, dependency or `unsafe`.

1. **The row of a cache.** The configuration says how many values the keys and the
   values of a text of `context` tokens hold: for every block and every token, one key
   and one value per head of keys. It is the count of the memory plan, in 32-bit
   values, and is refused as the plan refuses it: a context of zero, a context past the
   trained one, a count that the machine cannot hold.
2. **A cache, cut in a row of the caller.** The length of the row states the context:
   it is the count above for some context, to the value. The cache keeps the row for as
   long as it lives; nobody else writes it. It knows its context and how many tokens it
   holds, and shows the keys and the values of these tokens, block by block, to be
   read. What the row holds before is never read: a row that held another text is cut
   again and starts empty.
3. **One token through every block.** The weights of a model take the number of a
   token, a cache, a row for the state and a working row. The state is written with the
   row of the token in the table of tokens, then goes through each block in order. The
   position of the token is the count of tokens that the cache holds; in each block the
   token sees the tokens of the cache, and its key and its value join them. When the
   last block is done, the cache holds one token more and the state is the one that
   the [scores](../../../docs/BLOCK.md#the-scores-of-the-output) are computed from.
4. **A full cache says so.** A token past the context is refused with the context in
   the refusal. Nothing slides, nothing is dropped, nothing wraps around: what to do
   with a text that is too long is the caller's decision.
5. **A token that is refused changes nothing that counts.** The cache holds the tokens
   that it held, with their keys and their values, and the next token goes on from
   there.
6. **The scores of the pinned model against another engine**, as a test: the measure
   of the block page, made once, becomes a scenario on the real file.

The working row is the one of a block: `block_working_len`, for the tokens that the
cache holds and one more, and never for more tokens than the context. A caller that
lends the row of the whole context once never lends another, and a full cache answers
that it is full, not that this row is short. The scores take the same row.

## Expected results

**The count of a cache**: 512 values per token for the small model; 57,344 per token
for the pinned model, 29,360,128 values at context 512: four times that is the
117,440,512 bytes of the [plan](../../../fixtures/bonsai-1.7b/memory_plan.tsv). For any context, four times the count is the figure
of `kv_cache_bytes` in 32-bit values, or both refuse.

**Refusals of the count**: a context of zero or past the trained context
(`ContextOutOfRange`, with the context asked and the trained one); a count of bytes
that the machine cannot hold (`SizeOverflow`): the pinned model at its trained context
on a 32-bit target.

**Refusals of a cache**: a row that is empty, that is not a whole number of tokens, or
that is longer than the trained context allows (`InvalidLength`).

**Refusals of a token**, looked for in this order:

1. a length (`InvalidLength`): a cache that was cut for a model of other sizes; a state
   that is not one row of the width; a working row shorter than a block needs for the
   tokens held and one more, or for the context when the cache is full;
2. a full cache (`ContextFull`, a new refusal that carries the context);
3. a token that is not in the vocabulary (`RowOutOfRange`).

   Up to here nothing is written: not the state, not the working row, not the row of
   the cache.
4. a result that leaves the 32-bit range, in any block (`NonFiniteOutput`): the state
   and the working row are to be discarded. The cache holds the tokens that it held,
   word for word; the place of the refused token may be partly written, and the next
   token writes over it.

No value that is infinite or not a number can come in: the state starts from the table
of tokens, whose values were checked when the weights were read, and only the cache
writes its row.

**A second writing in Python**, with no code of the crate, writes a record for the small
model: `scripts/model_session.py`, from the mirrors of the block, each step held by the
exact check of the block. It records:

- the count of a cache for a few contexts;
- two texts, the tokens 4, 0, 2, 0 and the tokens 1, 3, 1: for each token and each
  block, the fingerprints of its state, of its key and of its value; then the five
  scores of the token, every word written out;
- it requires what the try showed: every state and every key is another row, and a
  value is the row of another value only in the first block, for the same token. The
  first token of the first text is the first token of the [record of the block](../../../fixtures/block/small_block.tsv), at
  the same position and seeing nothing: its lines must be the same words in both
  records.

About two and a half minutes on one core.

**A record from another engine** for the pinned model: `scripts/session_reference.py`
reads `ids.i32.bin` and `logits.bin` of BitGPU, each held to its length and to its SHA-256,
and writes for each of the 12 tokens the five highest scores with their tokens, the
size of the row of its scores, and one score in 1,024: 149 values. It computes nothing
but that size and that order.

## Acceptance

New scenarios in `features/session.feature`, each mapped to one Rust test. The letter
is S, for sessions: S01, two sessions that generate in turn, stays planned until a
token is chosen by the engine.

| Scenario | Proof |
|---|---|
| S02 | the two texts through the two blocks of the small model, each in a cache of its own: after each token, its state and, in each block, its key and its value, word for word against the script, and its five scores; the count of tokens held after each; the same words when the row of the cache, the state and the working row hold values that are no number before the call, and when the row held another text |
| S03 | the count of a cache for the small model against the script and for the pinned configuration against the plan; four times the count against `kv_cache_bytes` at each context tried, and against exact arithmetic where the machine cannot hold it; the refusals of the count; the refusals of a row, each alone, one value short and one value long |
| S04 | a cache of three tokens takes three tokens and gives the words of the record; the fourth is refused with the context, and nothing is written: the state, the working row and the whole row of the cache are compared; a cache of one token takes one |
| S05 | the refusals of a token in the stated order, each part of each control alone; nothing written by the first three; then a result out of range in the second block, with weights made for it: the cache holds the same tokens and the same words, and the next token, with the weights of the record, gives the words of the record |
| S06 | the two texts in turn on the same weights, each in its cache, with one state row and one working row for both: each gives the words of its record |
| S07 | while a text goes through the blocks and its scores are written, nothing is asked of the system: a counter in front of the allocator, in a test program of its own |
| S08 | on the whole pinned file, the 12 tokens of BitGPU in a cache of context 512, a row of 117,440,512 bytes: each recorded score within 0.0002 of the one of the engine; the five highest scores name the same tokens in the same order; the size of each row of scores within a distance fixed after the first run and written with its measure. The last token alone in an empty cache is more than a thousand times further. Ignored in a default run; asked without the file, it fails |

The Python scripts run in CI and must find the committed records again: the one of the
small model on both Linux runners in the usual workflow, the one of BitGPU in the
workflow of the real model, which fetches one file more at the pinned revision. Each
script has a test that alters each line of its record and removes each of its controls
alone. They run under Python 3.9 and 3.12. Each script reads each file once.

The validation record will hold deliberate faults put in the Rust code and in the
scripts, each part of a compound control removed alone, and the test that catches each.

S02 to S07 run in the default test run on x86-64, ARM64 and WASM32, and with the minimum
Rust version. S08 runs on the real file on x86-64 and on native ARM64. Every earlier
scenario and every earlier record must be found word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy of the CI, the WASM32 targets.
The lists of paths of the workflows hold every file that their steps run, and the
[test of the lists](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py) says so.

## What the owner's study asks, and where it goes

The study asks four things of the consumer of the tokenizer. This slice takes numbers
of tokens and no text: it is not that consumer yet. One request applies here already
and is in the scope; the three others are written in the [TODO](../../../TODO.md) as requirements of
the next slice, where a text first meets the model.

| Request of the study | Where |
|---|---|
| the consumer reports every limit of capacity | here: a full cache refuses, with its context (S04) |
| the special tokens are kept for the template; a marker that a person typed is text | next slice: the template writes the markers, what a person typed is read with `Markers::AsText` |
| the parts of a text that arrive apart are joined before the cut | next slice |
| a long piece is never cut to fit a row | next slice |

The delivery record of the tokenizer said that these requests "go into" this scope:
they are listed here and handed on, not done here.

## Out of scope

- A text. No template, no parts joined, no text put back together from tokens: the
  next slice.
- The choice of a next token: the sampler, after it. Scenario S01 stays planned.
- Going back in a cache, or keeping the start of a text for another: a cache is cut
  again from its row.
- Keys and values in 16 bits, in 8 bits, or in pages (K01). The plan counts 16-bit
  values because llama.cpp stores them so; the cache of the engine holds 32-bit values.
- The memory plan itself. It still takes the scratch from its caller; the page of the
  plan will say what a text needs, to the byte.
- The comparison with the reference run of llama.cpp, which rounds to 8 bits before
  each product: TG-006, with its own thresholds.
- Speed. About 10 seconds for one token of the pinned model on one core of the
  development machine: the kernels are TG-008.
- No change to the reader, the operators, the positions, the attention, the
  configuration, the weights, the block or the tokenizer.

## Dependencies

None added. Python 3.9 for the scripts, as for the others.
