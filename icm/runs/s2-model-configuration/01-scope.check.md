pass

Scope review, 2026-12-25: the slice is the next action named by the delivery record of
the [previous run](../s2-attention/04-delivery.md). It serves US-02, US-03 and US-04 of the [PO](../../../docs/PO.md)
and opens the "Qwen3 model configuration" of TG-005. Its inputs are in the repository,
and what the reference runtime reads was read in its pinned source, not recalled.

The expected lines come from the Python script, run before any Rust code under Python
3.9.25 and 3.12.16. They are expectations: the validation record will hold the runs. The
five fingerprints of the tables are those that the fixture of the positions holds for the
plan of the pinned model, which that slice wrote by hand.

Decisions taken here, open to the owner's correction:

- **Every key is required**, and the defaults of the reference runtime are not
  reproduced. The memory plan made the same choice. A file that leaves a key out is
  refused by naming the key.
- **Only the `yarn` extension is read.** The positions also know a model without
  extension, but no pinned file declares one and none was run by the reference: such a
  file is refused, not guessed.
- **A key that is not read is refused** when it belongs to the `qwen3.` or to the
  `prism.` family. Several of them change what the reference computes: the factors and
  the thresholds of the extension, the Hadamard rotations. The engine cannot tell the
  harmless ones apart, so none passes. The other families are left to their own slices.
- **A tensor that is not read is refused**, and so is a known tensor stored otherwise.
  A bias or a separate output table would change the result; a matrix in 32-bit floats
  would need another product. A file is either the one that the engine computes with,
  or it gives no configuration.
- **The figures of a configuration cannot be written by hand.** The memory plan keeps
  its open figures, which only count bytes. The plans of a configuration drive the
  computation: they come from a checked file or not at all.
- **The refusals of the memory plan grow by five**, in the same type: a caller that
  reads a model gets one kind of refusal. Nothing that the memory plan refuses today
  changes.
- **The tensors are judged after the keys**, the two outside the blocks first. A file
  with several faults names the first one in the stated order only.
- **The two plans decide what they accept.** The frequency base, the factor and the
  parity of a head are refused by the constructors of the earlier slices; this slice
  names the key at fault and adds no rule of its own. The epsilon has no constructor:
  its rule is the one of the normalization, and a test holds the two together.
- **The pinned figures are tested twice**: in the default test run, on a directory
  built from the recorded keys and tensors, on every target; and on the real file in its
  own workflow. The first shows what the engine reads of such a directory, the second
  that the real file is such a directory.

No code or runtime success is implied by this gate.
