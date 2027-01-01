# TG-013 · A model of any size on a graphics card

On `feature/tg-013-execution-plan`, stacked on `feature/tg-013-file-capacities`. The rule of the
[slice before](../s7-file-capacities/01-scope.md) reaches the graphics card: what the file says
is counted from the file.

Today the card serves one file at one context. 28 blocks, 512 places, a vocabulary and the size
of every buffer are written in [resident.rs](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/resident.rs), in
the page and in the shaders. The hybrid files run on a card only in the
[prototype](../../../research/hybrid/engine/), which the engine does not use.

Three slices share this record.

1. **The plan.** From a file, the settings and the limits of a card, the engine counts every
   buffer, every kernel with its constants, every call and what it is given. It holds for the
   1.7B and for the hybrids. Nothing is created before the plan is accepted.
2. **The kernels and the page.** One set of shaders, whose dimensions come from the plan. The
   browser runs the plan and decides nothing; the worker reads the hybrid files.
3. **The phone.** The page opens a hybrid file, and the same answers come out of a phone.

## The plan

| Given | Kept to |
| :--- | :--- |
| the context asked for, up to the length that the file declares | no bound of ours: the card, the budget of the caller or the file refuses, each by its name |
| the keys and values of a text | the plan says what one place costs in each block; who holds the places is decided apart |
| a budget, when the caller gives one | it must hold the whole context asked for, to the byte |
| a block on the processor beside others on the card | refused by its number: nothing carries the rows yet |

Every size is counted on 64 bits. A limit of the card that is absent or too low is refused by
its name, with the buffer or the kernel that needs it. No optional function of a card is needed.

Acceptance: [W117 to W131, and W97](../../../features/gpu.feature). The expected values come from
a [Python reference](../../../fixtures/hybrid/GPU_PLAN.md) that shares no code with the engine.
At the context of its first kernels, the plan of the 1.7B keeps the sizes that it had.

This slice is complete only when the constants of `resident.rs` are gone. The page calls them, so
they leave with the page of the second slice.

Outside: how the keys and values are stored and how they follow a text (W108), the native program
on a card, any speed.

No speed is claimed: no leaf of the [tree of conjectures](../../../research/conjectures/README.md)
is tested.

## The kernels and the page

The second slice, on `feature/tg-013-card-executor`. The plan says all that a card is asked for.
This slice asks it, then opens the page to the hybrid files.

| Given | Kept to |
| :--- | :--- |
| the plan of a model | one piece of code follows it, for every model and every card. It chooses no size, no order and no place, and asks the card for the limits of the plan and no others |
| the shaders | one set, for a page and for a program. The plan gives every dimension, to the 1.7B too: the context of its former kernels no longer holds it |
| a model file | read by pieces, its positions on 64 bits, its SHA-256 counted on the way. No token comes before the whole file is proven |
| a request | one form for every model: no length of ours bounds the prompt or the answer |
| the end of a text | decided by the engine, at the token where the [sessions on the processor](../../../docs/GENERATION.md#what-stops-a-session) end it |
| a budget of the card | none unless the caller gives one, then on 64 bits. It must hold the whole context asked for |
| a card that is absent, too small, full or lost | said by its name, with the setting to change when one is the cause. Nothing is computed on the processor instead |

Acceptance: W45 to W66, W98, W111 and W132. Each one enters a [feature file](../../../features)
before its code. A scenario that only a browser can run is linked to the test that runs it and to
its record, and `check_bdd.py` holds the link. On a graphics card:

1. the small hybrid files follow the processor after each block and each token, within named
   bounds;
2. the real 4B and 9B files give the tokens that the
   [prototype](../../../research/hybrid/engine/EXACTITUDE.md) gave to the same requests. Longer
   ones are compared with a reference runtime, on a graphics card too. A gap is classed by its
   margin;
3. the real 1.7B gives what its former kernels gave at their context. At a longer one it gives the
   tokens of the processor, or a gap classed the same way;
4. the 27B opens by pieces in a browser and gives a few tokens, or the limit that stops it is
   named;
5. a change of `web/worker.mjs` is checked by a real generation in a browser, and by a short trial
   of the [bench](../../../research/hybrid/bench/README.md).

Outside: how the keys and values are stored and how they follow a text (W108 to W110), which is
decided apart; the native program on a card; the phone; any speed.

## The keys and values that follow a text

The third slice, on `feature/tg-013-kv-follows-text`, stacked on the branch of the second. Both
slices before it left this out. The phone comes after it.

| Given | Kept to |
| :--- | :--- |
| a model that opens | the card takes the places of a first token, whatever the context |
| a text that goes on | the places of its prompt, then twice as many each time that it is about to need more, up to the whole context. They come before the submission that needs them |
| a growth | every block has its new places, or none has. The card never holds the keys and values twice |
| what is computed | no kernel, no constant and no other buffer changes. The tokens and the scores are the same, to the bit |
| a budget of the card | it counts the whole context, and holds at every instant |
| a card without room for more | fewer places, down to the next one. Then the tokens already chosen are given and the text ends with `memory`. The model stays open |
| a prompt whose places have no room | refused as `InsufficientMemory`, with the setting `context` |

Acceptance: [W108](../../../features/gpu.feature) against a Python reference that shares no code with
the engine, [W109](../../../features/generation.feature) on a graphics card, and
[W49 and W50](../../../features/worker.feature) again, while a text takes its places too. The real
1.7B gives its recorded tokens with the submissions that it had, and the real 4B and 9B answer the
recorded requests as before. `web/worker.mjs` changes, so the short trial of the
[bench](../../../research/hybrid/bench/README.md) is asked for again.

Outside: keys and values in fewer than 32 bits, the native program on a card, the phone, any speed.

## The kernels that read a batch

The fourth slice, on `feature/tg-013-batch-kernels`, and the first of the reading of a prompt by
batches: several known tokens go through a block together. This slice brings the kernels and their
proofs. No plan lays a batch yet, so no answer and no speed changes.

| Given | Kept to |
| :--- | :--- |
| a batch of `count` tokens, up to the most that its kernels were made for | the rows, the memories and the place of the text that `count` calls for one token give, to the bit |
| a batch that is not full | nothing is written past its last token |
| several tokens with a value that is not finite | the fault of the smallest place is kept, whichever token raises it first |
| one token | the same plan, line for line: the record of the plans does not change |
| a row that has not the length of one token | refused when the kernel is made |

Acceptance: each kernel of a batch beside the kernel of one token, on a real card, and every other
proof of the judge again, since the shaders of one token change too. "To the bit" holds for the cards
where the proof has passed, and they are named: WGSL lets each card round in its own way.

Outside, for the next slices: the setting `batch`, the rows and the lists of a batch in the plan, and
what submits them (W76 to W82 of the approved plan). The attention is still called once for each
token. No phone, no speed.

## Reading a prompt by batches

The fifth slice, on `feature/tg-013-batch-reading`. The kernels of the slice before are called: a plan
counts a batch, a submission carries it, and a host says whether its card can take it.

| Given | Kept to |
| :--- | :--- |
| the setting `batch`, the most known tokens read together | no value of ours: without it, each token goes alone, as before |
| a batch above `steps` | brought to it, and the account says so |
| a card whose shader language has no packed product | refused by the name `batch`, before anything is created. One token at a time is served |
| the last token of a prompt, and the answer | one token at a time |
| a request that is cancelled | stops between two batches, and the next text starts clean |

Acceptance: [W76 to W82, W135 and W136](../../../features/gpu.feature). The sizes and the calls of a batch
come from a [Python reference](../../../fixtures/hybrid/GPU_PLAN.md) that shares no code with the engine.

Outside: the value to use, any speed, the 1.7B, the command line, a phone.
