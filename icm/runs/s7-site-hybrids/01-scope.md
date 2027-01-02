# TG-013 · The home page opens the 2B, the 4B and the 9B

The module of a card computes the hybrid files and holds their conversation. The home page still
offers the 1.7B alone, at 512 tokens, and says that nothing else runs in it. The owner wants the
other models online before anything else.

On `feature/tg-013-site-hybrids`, from `feature/tg-013-hybrid-conversation`. For US-08, US-10 and
US-13.

1. **The menu opens what the device opens.** The 1.7B everywhere. The 2B, the 4B and the 9B on the
   graphics card of a computer. The 27B stays closed: the module of a page does not address it yet.
   Each closed model says why.
2. **Auto promises nothing.** No browser says how much memory of a card is free. Auto takes the
   1.7B, and the larger ones are a click away, with what they need.
3. **The context is the one of the file**, 32,768 or 262,144 tokens, on every path. The page writes
   no quota and no budget.
4. **The thinking.** Think first opens for a model that thinks, and holds at every answer until the
   visitor takes it off. The thought is written apart, with its count, and can be stopped.
5. **The figures are measured.** Once a model has answered, the memory is the one that the engine
   counts, on a card and on the processor.
6. **A kept file is a whole file.** Each model has its own, written as it comes and read again,
   against its digest, before it is used.

## What the processor needed

Without a card the module took the keys and values of the whole context at the opening. At the
context of its file the 1.7B did not open, and a page that asked for half each time held 2.2 GiB for a
question of twenty tokens. The places now follow the text there too (W142).

Acceptance: W105 to W107, W115, W116, W140 and W141 of
[site.feature](../../../features/site.feature), W142 of [worker.feature](../../../features/worker.feature).

Outside: the 27B; a cache in fewer bits; any speed.

## On a phone

Added on 2027-01-01 at the word of the owner, on `feature/tg-013-site-phone`. The three larger models
were closed on a phone until somebody checked them there. They now follow the limits that the page
reads, as on a computer, and the menu says that nobody checked them on a phone yet. W141 changes its
sentence and keeps its number. The trial on a real phone is the owner's.

## A prompt read by batches

Added on 2027-01-02 at the word of the owner, on `feature/tg-013-site-batches`. The engine can
[read a prompt by batches](../../../docs/WEBGPU.md#a-prompt-read-by-batches), and no page asked for it. The
chat now does for the 2B, the 4B and the 9B, with the 8 tokens that its submissions already hold.
Acceptance: W144.

## The thought in a drawer

Added on 2027-01-02, on `feature/tg-013-site-drawer`, after a use of the page on a phone. The thought
opened by itself and grew without limit, so its last words went under the box, and under the keyboard
when there was one. It now waits in a closed drawer. Opened, the drawer keeps to a share of the screen
and follows the last words. The signs n and u of the README replace the three arches that waited and
the pen that wrote. Acceptance: W36 and W140, with their new sentences. No new scenario.

Outside: the answer itself. It still grows under its question, and nothing scrolls by itself (W31).

## Four lanes to a row

Added on 2027-01-02, on `feature/tg-012-four-lanes`. On my OnePlus 15, the 1.7B gave
[120.16 tokens per second with four lanes to a row](../../../research/prefill/ADRENO.fr.md), for 76.12
with sixteen. On the RTX 5070 Ti, [four were slower](../../../research/prefill/ARCHITECTURE.fr.md). The
page opened every card with sixteen, and the kernels of the hybrids took no other count. They now take
both, and the page asks for four on a phone and on an ARM machine. Acceptance: W141, with a new sentence,
W121 and the exact products of a card, over both counts. No new scenario.

Outside: the command line, which keeps the sixteen of its settings, and any other count of lanes.

Changed the same day, on `feature/tg-013-hybrid-lanes`: four lanes are for the 1.7B alone, and a hybrid keeps
sixteen on every card. [The 9B was slower on my phone](03-validation.md#the-9b-on-my-phone-in-4-bits) once the
page asked for four. Acceptance: W141, whose sentence says it.

## The signs of a formula

Added on 2027-01-02, on `feature/tg-013-hybrid-lanes`. An answer of the 9B showed `$\times$` as typed. A formula
on one line now shows its signs. One that holds a command unknown to the page stays as typed, whole, and
so do prices and code. Acceptance: W38, with a new sentence. No new scenario.

Outside: a formula over several lines, a fraction drawn one above the other, and fences of code.

## The 27B on a computer

Added on 2027-01-02, on `feature/tg-013-site-27b`. The file of the 27B has 5,993,834,848 bytes, past what
32 bits count, and a page runs the engine in 32-bit WebAssembly: its directory could not be read there. The
positions of a file are now counted on 64 bits on every machine. The menu opens the 27B on a computer with a
graphics card, and closes it on a phone and on a processor alone. Acceptance: G13, W105 and W141, whose sentences
follow. No new scenario.

Outside: a phone, and the 27B on the processor of a browser.

## The cache of a hybrid in 4 bits

Added on 2027-01-02, on `feature/tg-013-site-h4`, from the [pages on a card](../s7-kv-16-bits/01-scope.md#third-slice-the-same-pages-on-a-graphics-card).
The chat asks a card to keep the keys and values of a hybrid in `h4`, the comfortable mode. The 1.7B stays in
`f32`, the only format that its kernels and the processor take. The loss of `h4` is the one
[already known](../../../docs/KV_CACHE.md#what-is-known-of-them). Acceptance: W115, with a new sentence, and W106
for the figures. No new scenario.

Outside: a choice of the format by the visitor, `h2`, and any speed.
