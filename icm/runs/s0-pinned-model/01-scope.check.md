pass

Scope review, 2026-12-23: the slice is the part of TG-002 that the delivery
record of TG-001 named as next action, and it matches G01 and the pinning
requirement of the PO. Inputs are public artifacts with a revision, a size
and a SHA-256 read from the publisher's API on that day. The reference is
code from another project at an already pinned revision.

Decisions taken here, open to the owner's correction: the reference is the
reader of llama.cpp (`gguf-py`), not a full runtime build; "tokenizer with a
known hash" means the official `tokenizer.json` by SHA-256 plus equality of
the vocabulary stored in the GGUF; the G01 test is ignored by default and
run by a dedicated workflow.

No code, download or test result is claimed by this gate. The project
licence, golden logits and device baselines stay outside this slice.
Next: 02_implementation.
