pass

Scope review, 2026-12-24: the slice is the next action named by the delivery record of
the [previous run](../s2-row-operators/04-delivery.md). It serves US-04, NFR-01 and ADR-005 of the
[PO](../../../docs/PO.md). Its inputs are in the repository, and the definitions were read in
the pinned source of the reference runtime, not recalled.

The expected words and the measured distances come from the Python oracle, run before
any Rust code. They are expectations: the validation record will hold the runs.

Decisions taken here, open to the owner's correction:

- **The pinned model extends its positions with YaRN, and so does this slice.** The file
  declares the type `yarn`, a factor of 4 and a trained context of 8192; the reference
  runtime then turns the slow pairs four times slower at every position, also under
  8192, and multiplies queries and keys by 1.1386. A plain rotation would not be the
  model.
- **The core gets its own logarithm, sine and cosine**, for the reasons that gave it a
  square root and an exponential: none exists without the standard library, and the C
  library's change from one platform to the other.
- **The definitions are those of the reference runtime's scalar code**, operation for
  operation: the angle is multiplied from one pair to the next and is not computed anew
  for each pair; the magnitude is reached through its three products. The compiler of
  the reference may fuse a product and a sum into one operation on some machines; this
  slice never does.
- **The quarter turns are taken away exactly**, for every finite float and not only for
  the angles of a context: a position is a whole number up to 4,294,967,295, and a
  function that is right only under a bound would be wrong without saying so.
- **A table per position, owned by the caller.** The reference computes the cosines and
  the sines of a position once and uses them for every head; here the caller keeps the
  row, and the rotation is an operator on rows like the four of the first slice.
- **A new error, `InvalidFrequency`**, names a base that is not a number over 1.
  A head, a factor and a trained context that make no sense are refused with the
  existing errors.
- **What is stated about the angle is relative.** Angles are 32-bit floats; far from the
  start of the context they cannot be closer to the exact angle than their own step.
  The page will say so instead of stating a distance that does not hold.
- **The oracle checks the plan, the angles and the rotation word for word** against the
  same operations done on fractions and rounded on whole numbers, in addition to the
  stated distances: a result that the definition fixes is required exactly.

No code or runtime success is implied by this gate.
