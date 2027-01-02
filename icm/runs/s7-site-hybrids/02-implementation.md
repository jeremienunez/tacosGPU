# What the page gains with the hybrid models

| Part | What it holds |
| :--- | :--- |
| [models.mjs](../../../web/site/models.mjs) | `fit`: what a device can open, with the reason; `pick`: what Auto takes |
| [records.mjs](../../../web/site/records.mjs) | the address, the digest, the thinking and the plan of each file, from the records of the repository |
| [model.mjs](../../../web/site/chat/model.mjs) | one kept file for each model, written as it comes and read again before it is used |
| [engine.mjs](../../../web/site/chat/engine.mjs) | the context of the file on every path, how a card computes, and the memory that the engine counted |
| [reasoning.mjs](../../../web/site/chat/reasoning.mjs), [turn.mjs](../../../web/site/chat/turn.mjs) | Think first, kept from question to question, and the thought apart from its answer |
| [troubles.mjs](../../../web/site/chat/troubles.mjs) | the sentence of each refusal, with the words of the engine |
| [places.rs](../../../crates/tacosgpu-web/src/processor/places.rs), [session.rs](../../../crates/tacosgpu-web/src/processor/session.rs) | the places of a text on the processor, and how many more to ask for |
| [cache.rs](../../../crates/tacosgpu-core/src/session/cache.rs), [greedy.rs](../../../crates/tacosgpu-core/src/session/greedy/mod.rs) | a cache copied to a longer row, and a generation that goes on in it |

Three choices:

- **No half context.** The page asked for the context of the file, then for half of it at each refusal,
  and read the file again each time. The engine now takes the places of the text, and the page asks
  once.
- **Places are doubled.** A text takes the places of its prompt and as many again, then twice as many
  each time. The copies of a whole answer stay below its length. When the machine has no room for twice
  as many, what is over what the text needs is halved, down to one token.
- **The model of a local file is known by its size.** The five files have five sizes, and the digest
  has the last word.

[The guide](../../../docs/WEB.md#home-page) says what a visitor finds, and
[its section on the context](../../../docs/WEB.md#context) how the memory follows the text.

## On a phone

`fit`, in [models.mjs](../../../web/site/models.mjs), no longer closes a model because the browser says that
it is on a phone. The same limits are read in the same order, and the sentence of an offered model says
that nobody checked it there. Nothing changes in the engine, in the download nor in Auto.

## A prompt read by batches

[engine.mjs](../../../web/site/chat/engine.mjs) gives `batch` the value of `steps`, for a file that has a
recurrent state and in a browser whose shader language has `packed_4x8_integer_dot_product`. Elsewhere it gives
nothing, and each token is read alone as before. How an answer is written does not change.

## The thought in a drawer

- [turn.mjs](../../../web/site/chat/turn.mjs): the drawer starts closed, follows the last words unless the
  reader goes up in it, and comes back over the box when it opens or when the height of the screen changes.
- [full.mjs](../../../web/site/chat/full.mjs) says when a keyboard takes the foot of the screen.
- [pals.mjs](../../../web/site/chat/pals.mjs) draws n and u. [turn.css](../../../web/site/chat/turn.css) moves
  them, and keeps them still when the visitor asks for less motion.

## Four lanes to a row

- [product.rs](../../../crates/tacosgpu-gpu/src/kernel/product.rs): the count is a constant of the two
  kernels of a ternary product, `SHARING`, which the plan takes from the setting `lanes`. A group of 128
  lanes computes 32 rows with four, and 8 with sixteen.
- [choices.rs](../../../crates/tacosgpu-gpu/src/plan/choices.rs) refuses any other count by the name of the
  setting, for the hybrids and for the 1.7B.
- [machine.mjs](../../../web/site/machine.mjs) says whether the card comes with an ARM processor: a phone,
  or one of five makers that the browser names.
- The records of the plans carry the constant. Their calls and their bytes are the same.
- [engine.mjs](../../../web/site/chat/engine.mjs), later the same day: `few` asks for four when the file has no
  recurrent state, which is the 1.7B. The kernels still take both counts for every file.

## The signs of a formula

- [maths.mjs](../../../web/site/chat/maths.mjs) turns a formula into plain text, before the bold is read. Copy still
  takes the text as the model wrote it.

## The 27B on a computer

- [The directory](../../../crates/tacosgpu-core/src/gguf/directory.rs) gives positions and sums of bytes on 64 bits. The
  length of one tensor still has to fit the machine that holds it, and is refused by a typed error when it does not.
- The plans of a processor keep their counts in the integer of the machine: one of 32 bits cannot hold this file.
- [models.mjs](../../../web/site/models.mjs): `computer` closes a model on a phone, with the reason.

## The cache of a hybrid in 4 bits

- [gpu_pages.py](../../../scripts/gpu_pages.py) computes what the pages take, with no code of the engine. The
  [record of the plan](../../../fixtures/hybrid/gpu_plan.tsv) has a line for each format, and the plan in Rust is held to it.
- [records.mjs](../../../web/site/records.mjs) names the format of each file once. The memory shown, the cost of a
  token and what [engine.mjs](../../../web/site/chat/engine.mjs) asks of the card follow it.

| Model | Before the first token | One token | Whole context, `f32` | Whole context, `h4` |
| --- | --- | --- | --- | --- |
| 2B | 538,855,492 | 3,216 | 6,979,610,692 | 1,381,910,596 |
| 4B | 1,211,744,644 | 8,576 | 18,387,140,996 | 3,459,891,588 |
| 9B | 2,482,183,940 | 8,576 | 19,657,580,292 | 4,730,330,884 |
| 27B | 7,435,769,412 | 17,152 | 41,786,635,844 | 11,932,063,300 |

In bytes, computed by the script above. A card counted the same for the 2B.
