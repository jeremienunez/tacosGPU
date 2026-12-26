pass

Scope review, 2026-12-26: the slice is the next action named by the delivery record of
the [previous run](../s2-tokenizer/04-delivery.md) and the first part of the last item of TG-005 in the [TODO](../../../TODO.md). It
serves ADR-004, US-02, US-04 and US-07 of the [PO](../../../docs/PO.md). Its inputs are in the repository,
or in the repository of BitGPU at the revision that the block page already pins, read
the same day. Two tries were made with throwaway scripts: the two texts go through the
small model without a refusal, and the scores that BitGPU recorded leave room between
the highest ones for a comparison of their order.

No expected value is written here: the records will come from the scripts, before any
Rust code.

Decisions taken here, open to the owner's correction:

- **The length of the row states the context.** The caller asks the count for a
  context, lends a row of that length, and the cache reads its context in the length.
  A context and a row given side by side could disagree; one statement cannot.
- **One row for the keys and the values.** The plan counts them as one item, and the
  caller lends one row. Where the keys end and the values begin is the cache's.
- **A full cache refuses.** No window slides and no token is forgotten by the engine:
  the study asks that a limit of capacity is reported, and what to drop from a
  conversation is a choice of the application.
- **One new refusal, `ContextFull`, with the context.** It joins the refusals of the
  crate (`Error`); the others of this slice exist already.
- **No going back in a cache.** A cache is cut again from its row, which costs
  nothing. Keeping the start of a text for another text is an optimization with its
  own proof to give, and nothing needs it yet.
- **The cache holds 32-bit values.** The 16-bit figure of the plan is the default of
  llama.cpp; no code of the engine stores 16-bit values, and the page will say so.
- **The expected values of the small model come from the second writing of the
  block.** Nothing is computed in a new way: the script only chains steps that the
  block slice holds against exact arithmetic, and each step goes through that check
  again. What is new in the script is which rows it hands to which step. The record
  of the block ties one of its tokens to the new record, and the comparison with
  BitGPU on the real file holds the same handing over in the engine from a source
  that neither wrote.
- **For the real file, a committed record of a part of the scores.** 149 scores in
  151,669 for each token, the five highest and the size of the row: the test then
  needs the model file alone, and still runs if the repository of BitGPU goes. The
  whole comparison, every score, was made once and stays written as a measure.
- **The scenarios are S02 to S08.** S01 is the planned scenario of two sessions that
  generate in turn: its subject is this one, so the letter is kept. S06 shows its
  second half, on tokens that are given; S01 itself waits for the sampler.
- **Three of the four requests of the owner's study go to the next slice.** They are
  about a text; this slice takes numbers. The [TODO](../../../TODO.md) now names that slice with the three
  requests in its line, so that they are not lost.
- **S08 costs about two minutes on each runner of the real-model workflow**, in
  release mode: 12 tokens, 28 blocks, one weight at a time.

Risks seen:

- The second half of S05 needs weights that make a result leave the 32-bit range in the
  second block and not in the first. Gains of the largest finite value in the second
  block should do it; if they do not, the implementation record will say what was
  used.
- The script of the small model adds about two and a half minutes to the usual
  workflow on each Linux runner.
