# How the keys and values of the executor follow a text

Read on 1 January 2027 in Chrome 159.0.8154.112 on an NVIDIA GeForce RTX 5070 Ti
Laptop GPU. The executor is the WebGPU path of the engine.

## The choice

The keys and values of a text take their places while it goes on. The other way was to take
those of the whole context when the model is opened. A text takes the places of its prompt,
then twice as many each time that it is about to need more, up to the context. Every block has
its new places, or none has. Then one block after the other copies its last piece into a larger
one, so that the card never holds the keys and values twice.

## What was compared

The scenario `bdd_w109` of [the generation](../../../features/generation.feature) was written
before the measure: the same tokens and scores, to the bit, and a memory that follows the text.
[The proof](../../../crates/tacosgpu-gpu/tests/support/judge/growth.rs) fills a context after a
prompt of five tokens, once while the places come, then once with all of them there. It bounds
the memory each time that tokens come: never under the places of the text, never over twice as
many. Both are rounded up to the step of the model.

### Growth

| Run | Small model | Pieces of the context | Tokens | Other tokens | Other scores | Times under the text | Times over twice |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | hybrid a | 3 | 131 | 0 | 0 | 0 | 0 |
| 2 | hybrid a | 1 | 16 | 0 | 0 | 0 | 0 |
| 3 | hybrid b | 3 | 27 | 0 | 0 | 0 | 0 |
| 4 | hybrid b | 1 | 16 | 0 | 0 | 0 | 0 |
| 5 | dense | 3 | 131 | 0 | 0 | 0 | 0 |
| 6 | dense | 1 | 124 | 0 | 0 | 0 | 0 |

The card held 3 to 6 sizes in turn. A planted fault, a copy 16 bytes short, is seen.

On the real 1.7B, with a context of 512 and 128 new tokens, the answer has the digest of the
reference. The card ends with 302,126,056 bytes, where the whole context takes 360,846,312.

## At the whole context of the files

Opened at the whole context of their files, with short texts, the three models give the recorded
tokens and hold what these texts need:

| File | Context | Held at most, bytes | Whole context, bytes |
| :--- | ---: | ---: | ---: |
| 1.7B | 32,768 | 438,244,328 | 7,778,276,328 |
| 4B | 262,144 | 1,240,826,244 | 18,387,140,996 |
| 9B | 262,144 | 2,511,265,540 | 19,657,580,292 |

The weights are in these numbers. The longest text had 512 tokens for the 1.7B, and 323 for the 4B
and the 9B. The whole context of the 4B and of the 9B does not fit on this card, of 12 GiB: a text
that gets there ends with its tokens and the reason.

## What this does not show

- The time that a copy takes: it was not measured.
- A short text after a long one. The places stay while the model is open, so the bound is twice
  the places of the longest text since the opening.
- The scores of the published files to the bit: only the small models were compared so.
- Another card, and keys and values in fewer than 32 bits.
- While a block is copied, the card holds one more piece of it. This is outside the bound.
