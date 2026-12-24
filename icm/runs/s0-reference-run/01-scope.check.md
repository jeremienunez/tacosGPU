pass

Scope review, 2026-12-24: the slice is the next action named by the delivery
record of the previous run, and it serves S0, ADR-005, US-04 and NFR-01 of the
PO. Its inputs are the pins already in the model page and facts read in the
pinned source of llama.cpp on that day. A trial on the owner's VM came before
this scope and shaped it: its figures belong to the validation record and are
not claimed here.

Decisions taken here, open to the owner's correction:

- A small C++ program enters the repository, in `reference/`. It measures
  with the reference runtime and is never linked to the engine, as the Python
  oracle is not.
- The recorded reference is the 32-bit path of the runtime, not its default
  settings, which keep attention keys and values as 16-bit floats. An engine
  that computes in 32-bit floats is compared with the same arithmetic.
- The repository keeps a summary of each row of logits and the SHA-256 of
  the full rows, not the rows themselves: 600 kB per token would be a large
  run artifact.
- The runtime is rebuilt from the verified source in each CI run, without a
  cache of compiled files.
- No scenario is added to the BDD registry: nothing in Rust reads these
  outputs yet.

No code, build or measurement is claimed by this gate. Memory accounting,
device metadata, baselines and the project licence stay outside this slice.
Next: 02_implementation.
