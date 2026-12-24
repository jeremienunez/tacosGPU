pass

Scope review, 2026-12-24: the slice opens TG-004, the next action named by the delivery
record of the previous run. It serves US-04, NFR-01 and ADR-005 of the
[PO](../../../docs/PO.md). Its inputs are in the repository, and the definitions were read
in the pinned source of the reference runtime, not recalled.

The expected words and the measured distances come from the Python oracle, run before
any Rust code. They are expectations: the validation record will hold the runs.

Decisions taken here, open to the owner's correction:

- **The core gets its own square root and exponential.** Without the standard library
  Rust has neither, on 1.81 and on 1.95: the probe is quoted in the scope. The two other
  ways were set aside: a dependency (`libm`) against the rule of a dependency-free core,
  or the standard library against `no_std`. Both would also give results that change
  with the platform's own mathematical library.
- **Same words on every machine.** The reference runtime does not give the same logits
  on x86-64 and ARM64 ([reference page](../../../docs/REFERENCE.md)). These operators use only
  operations that IEEE 754 defines exactly, in a fixed order, so the fixture can record
  words and not approximate values.
- **The definitions are those of the reference runtime's scalar code**, operation for
  operation: for the normalization, 32-bit squares in a 64-bit sum. Its vector
  approximations of the exponential are not reproduced.
- **In place.** Each operator overwrites its first row of values and needs no second
  buffer. The caller copies first when the input must be kept.
- **Non-finite values are refused**, on input and on output, as the 1-bit products do.
  A new error, `InvalidEpsilon`, names a bad epsilon.
- **TG-004 in three slices**: this one; then the embedding lookup and the rotary
  positions, which need a sine and a cosine; then grouped-query attention.
- **Distances are stated in steps of the last digit**, with the range where they hold.
  The oracle checks them on its own values; they are not proved for every input.

No code or runtime success is implied by this gate.
