# TG-013 · A model of any size on a graphics card

On `feature/tg-013-execution-plan`, stacked on `feature/tg-013-file-capacities`. The rule of the
[slice before](../s7-file-capacities/01-scope.md) reaches the graphics card: what the file says
is counted from the file.

Today the card serves one file at one context. 28 blocks, 512 places, a vocabulary and the size
of every buffer are written in [resident.rs](../../../crates/tacosgpu-web/src/resident.rs), in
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
| a text that grows | the keys and values take the prompt at the start, then twice as many places, never past the context; less when the card refuses, down to one step; no more than one block is ever held twice |
| a budget, when the caller gives one | it must hold the whole context asked for, to the byte |
| a block on the processor beside others on the card | refused by its number: nothing carries the rows yet |

Every size is counted on 64 bits. A limit of the card that is absent or too low is refused by
its name, with the buffer or the kernel that needs it. No optional function of a card is needed.

Acceptance: [W117 to W131, W97 and W108](../../../features/gpu.feature). The expected values come
from a [Python reference](../../../fixtures/hybrid/README.md) that shares no code with the engine.
At the context of its first kernels, the plan of the 1.7B keeps the sizes that it had.

This slice is complete only when the constants of `resident.rs` are gone. The page calls them, so
they leave with the first commit of the second slice.

Outside: 16-bit keys and values, the keys and values kept on the processor, the native program on
a card, any speed.

No speed is claimed: no leaf of the [tree of conjectures](../../../research/conjectures/README.md)
is tested.
