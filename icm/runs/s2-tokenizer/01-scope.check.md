pass

Scope review, 2026-12-26: the slice is the next action named by the delivery record of
the [previous run](../s2-block/04-delivery.md) and the fourth item of TG-005 in the [TODO](../../../TODO.md). It serves the
"compatible tokenizer" of the MVP, US-02 and US-04 of the [PO](../../../docs/PO.md). Its inputs are in the
repository or in the source of the reference runtime at its pinned commit, read the same
day. The lists of the pinned file were read with a throwaway script: every property
that the scope relies on holds there. The program of the reference runtime cut texts
with a vocabulary of 266 tokens written for the try: the slice can be shown on a small
vocabulary in the usual CI, with expected tokens that the engine did not write.

No expected token is written here: the records will come from the reference runtime,
before any Rust code.

Decisions taken here, open to the owner's correction:

- **The expected tokens come from the reference runtime, not from a second writing in
  Python.** Tokens are whole numbers: the reference gives them exactly, for the pinned
  file and for a small vocabulary alike. A Python tokenizer beside it would be a third
  writing with no say of its own. The scripts of this slice only drive the reference
  and hold its records; they compute no token.
- **The engine cuts as the reference runtime does, where the publisher's file differs.**
  The file `tokenizer.json` composes characters before it cuts; the reference runtime
  does not. The recorded token ids are those of the runtime, and the engine is held
  against them.
- **The classes of the characters are those of the reference runtime, kept as a table
  in the crate.** 797 runs, about 6 kB. The record is read in the pinned source, which
  the workflow of the reference run already fetches: no new fetch from a third party.
  That these classes are those of Unicode 15.1.0 was measured once and is held by no
  test.
- **The table in the Rust code is a written file, found again by a script.** A table
  of this size cannot be typed. The file that holds it says so and is not edited by
  hand.
- **Markers are looked for from the left, the longest at each place.** The reference
  runtime looks for the longest marker of all first, wherever it is. Both give the same
  cut unless a marker ends as another begins; such a vocabulary is refused, and the
  pinned file has no such pair.
- **A vocabulary must be closed.** Each byte has a token, and both texts of a merge and
  their joining are ordinary tokens: a piece is then always made of tokens, and the
  engine keeps numbers, not texts, for the pairs. The reference runtime keeps texts and
  falls back to bytes when a joining is no token. The pinned file is closed.
- **A queue, as in the reference runtime.** Going once through the merges in the order
  of their ranks gives other tokens when a merge has a lower rank than the merge that
  makes one of its texts: a text of the small record is written for it. Looking for
  the lowest rank again after each merge gives the right tokens in a time that grows
  with the square of a piece. A queue gives them in the order of n log n for a piece
  of n bytes.
- **The caller lends the working row: seven numbers per byte of the longest piece.** A
  text made of one piece of a megabyte needs 28 megabytes, or is refused with that
  figure. Nothing in the engine grows with a text.
- **A crowded index is refused.** The tables are searched by steps from a place that a
  short computation gives. A file made so that every token falls at the same place
  would be read in a time that grows with the square of its lists.
- **`<think>` and the five other user-defined markers are tokens even in a text that a
  person gives**, as in the reference runtime. A program that must not let a person
  write them has to remove them itself. The page of the tokenizer will say so.
- **The padding token is not read.** A batch of one never pads.
- **New names for the scripts: `reference_classes.py` and `reference_tokens.py`.** The
  workflow of the reference run already starts on `scripts/reference_*.py`.
- **A new letter for the scenarios: D.** T is taken by two planned scenarios.

No code or runtime success is implied by this gate.
