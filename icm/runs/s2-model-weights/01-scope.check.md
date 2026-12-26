pass

Scope review, 2026-12-25: the slice is the next action named by the delivery record of
the [previous run](../s2-model-configuration/04-delivery.md). It serves US-02, US-03 and US-04 of the [PO](../../../docs/PO.md)
and continues the "Qwen3 model configuration" of TG-005. Its inputs are in the
repository. The figures of the small file were counted from its record, those of the
pinned file come from its reference manifest, and the sign of its scales was measured on
the file itself, once.

No expected word is written here: the record of the small file will come from the Python
script, run before any Rust code under Python 3.9.25 and 3.12.16.

Decisions taken here, open to the owner's correction:

- **Two slices where the TODO had one.** The views first, the block on one token next.
  Each has its own second writing in Python, and the reviews of the earlier slices were
  mostly about these scripts: a smaller script is easier to read whole.
- **Weights keep their configuration and cannot be built by hand.** The tables of a block
  have the sizes that the figures give because the same reading checked both. A block
  that takes these weights will not check their sizes again.
- **Gains are written into a row of the caller.** The file stores them at a place that
  need not suit a float in memory, and the crate has no `unsafe`: the bytes are read four
  by four. The normalization is unchanged and still takes a row of floats.
- **Every weight is checked at reading, and a weight that is not a number refuses the
  file.** The reference runtime does not look; its result would be no number. The
  operators already refuse such a scale or gain when they meet it: here the refusal
  comes once, before any computation, and names the tensor.
- **A cut file is refused before its weights are walked.** Every payload is looked for
  first, then every value. A file with both faults names the cut tensor.
- **Two new refusals, in the type of the memory plan and of the configuration**: a caller
  that reads a model still gets one kind of refusal. Nothing that is refused today
  changes.
- **A block is asked by its number and found again each time**, by 11 lookups in the
  index of the directory. Keeping 28 blocks would need memory that the crate cannot ask
  for, or a row of slots lent by the caller. No cost is claimed for the lookups: it will
  be measured with the block.
- **One addition to the file of the 1-bit view**: a way, kept inside the crate, to build
  the view over scales that the reading has already walked. Without it each block asked
  would walk its scales again. It is added after the last function of the file, so the
  part that the [edge study](../../../research/edge/README.md) read is unchanged; the public view still walks its
  scales, and a product still refuses a scale that is not a number.
- **The file of the small model is not committed.** It is 190 KB of drawn bytes. The
  record states the seed of each tensor; the script and the tests each build the file and
  must agree on its length and on a fingerprint of all its bytes.
- **No new script reads the real file.** What the views of the pinned file must hold is
  already in its reference manifest, from the reader of llama.cpp: the CRC-32 of each
  payload. The test packs the weights again and compares. It packs a scale as a number
  over zero, as the pinned file stores every one: a file with a negative scale would
  fail this test, not pass it wrongly.
- **No product in this slice.** The views are checked weight by weight. The product of a
  table through its view, and its second writing, come with the block.

No code or runtime success is implied by this gate.
