pass

Scope review, 2026-12-26: the slice is the next action named by the delivery record of
the [previous run](../s2-model-weights/04-delivery.md) and the third item of TG-005 in the [TODO](../../../TODO.md). It serves US-02
and US-04 of the [PO](../../../docs/PO.md). Its inputs are in the repository, and the order of a block was
read in the source of the reference runtime at its pinned commit. The figures of the
small model were counted from its records. A throwaway script made of the mirrors of the
earlier slices took three tokens through its two blocks without a refusal: the slice can
be shown on the file that the weights are already held on.

No expected word is written here: the record will come from the Python script, run
before any Rust code under Python 3.9.25 and 3.12.16.

Decisions taken here, open to the owner's correction:

- **`Q1Matrix::gemv_f32` changes how it adds.** It added its products in a 32-bit sum.
  It will add them in a 64-bit sum, rounded once, as the attention adds a sum of products
  since its slice and as the scalar code of the reference runtime does. No expected
  value held the 32-bit sum: Q11 to Q14 give sums that are exact both ways and must stay
  as they are. A second product beside the first would leave two definitions in the
  crate.
- **The products are not those of the reference runtime.** The runtime rounds to 8 bits
  before each product with a 1-bit table. The engine multiplies 32-bit floats: what the
  scalar code of the runtime would give for the same weights stored in 32 bits. How far
  that is from the recorded runs is the subject of TG-006.
- **The weights of a block carry the configuration.** A block needs the epsilon, the
  plan of the attention and the plan of the positions. They come with the weights, from
  the one reading: a caller cannot give the figures of another file.
- **A block takes a position, not a table.** It writes the table of the position at each
  call: 28 times per token for the pinned model, where once would do. In return a caller
  cannot give the table of another position or of another plan. The cost is not
  measured here.
- **Keys and values are rows of the caller, the last one written by the block.** One row
  per visible token, in 32 bits. The block checks the rows of the tokens seen before,
  and the attention then looks at every value again: two readings, so that a bad value
  is refused before anything is written.
- **One working row, at least as long as the count.** A caller makes one row for its
  longest text and gives it whole at each call.
- **The output scores are in this slice.** They are one normalization and one product,
  both in hand once the product is defined. The record then holds a token from its row
  of the table to its scores.
- **A new exact check for the product, on whole numbers.** The one of the attention is
  on fractions and would take minutes for one block. The new one is held against it on
  short sums.
- **The new script takes no manifest from its command line.** It reads the manifest of
  the small model through the reading of the script of the weights, with its limit of
  2,000,000 values. The review of pull request 22 was about a script that took any
  manifest.
- **Nothing is computed on the pinned file.** No independent source says what a block
  gives there.
- **A new letter for the scenarios: B.**

No code or runtime success is implied by this gate.
