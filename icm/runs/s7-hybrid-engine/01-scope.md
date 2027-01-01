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
