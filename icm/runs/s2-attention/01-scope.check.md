pass

Scope review, 2026-12-25: the slice is the next action named by the delivery record of
the [previous run](../s2-embedding-rope/04-delivery.md). It serves US-04, NFR-01 and ADR-005 of the
[PO](../../../docs/PO.md). Its inputs are in the repository, and the definitions were read in
the pinned source of the reference runtime, not recalled.

The expected words and the measured distances come from the Python oracle, run before
any Rust code. They are expectations: the validation record will hold the runs.

Decisions taken here, open to the owner's correction:

- **The definition is the scalar code of the reference runtime**: 32-bit products added
  in order in a 64-bit sum. Its builds use vector code with another order of additions
  on each architecture, so their words are not ours. The first slice made the same
  choice for the normalization.
- **A token sees the rows that the caller gives.** The reference adds minus infinity to
  the scores of the tokens to hide. A hidden token then has a share of exactly zero and
  adds a zero to each sum, so the words are the same; here no mask is built and no
  hidden key is read.
- **One token at a time.** The operator takes the queries of one token. A prompt of
  several tokens is one call per token, each with the keys up to its own.
- **The softmax is the operator of the first slice**, called on the scaled scores, and
  the square root of the scale is the one of the first slice: nothing is written twice.
- **The shares of one head are public**, beside the whole operator: they are what the
  oracle can require word for word before any value is mixed, and a caller can read
  them.
- **Every value given must be a number**, also in the heads that a call does not read:
  one rule, checked before anything is written.
- **Three steps of a block are chained in one scenario**, with the functions of the two
  earlier slices: it is the first place where their rows meet. The projections with
  1-bit tables stay out: the block itself belongs to TG-005.
- **The oracle requires the word**, for the scale, each score, each share and each mixed
  value, in addition to the stated distances: a result that the definition fixes is
  required exactly. The exponential inside a share is the one of the first slice, held
  by its own check, which states a distance only.

No code or runtime success is implied by this gate.
