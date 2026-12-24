pass

Scope review, 2026-12-24: the slice is the next action named by the delivery
record of the previous run. It serves the memory plan of the PO's inference
pipeline, its KV formula, US-07 and NFR-03. Its inputs are in the repository:
the reader, the ledger and the reference manifest of the pinned file.

The expected figures were computed from the manifest before any Rust code,
and three of them were seen in the log of the reference runtime on the
owner's VM. They are expectations: the validation record will hold the runs.

Decisions taken here, open to the owner's correction:

- Only what the file fixes is counted. Scratch, staging and margin stay with
  the caller, who must state them: a plan cannot be admitted on the file's
  share alone.
- The keys must be present, as they are in the pinned file. The defaults that
  llama.cpp applies to absent keys are not reproduced: a directory that lacks
  a key is refused.
- The tokenizer item is its stored bytes, a floor for a tokenizer at work.
- The KV cache is counted for exactly the requested context. llama.cpp rounds
  small contexts up to 256 cells; this is not reproduced.
- Device metadata is left to a later slice: it needs real devices.

No code or runtime success is implied by this gate.
