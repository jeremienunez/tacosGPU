# Isolated Android sweep

[prepare.py](../../../research/oneplus/prepare.py) exports the pinned tree
and adds [parallel.rs](../../../research/oneplus/parallel.rs) in that
disposable copy only. Its Q1 projection uses contiguous, disjoint rows.
The caller computes one stripe and scoped threads compute the rest. The
serial F32 multiplications and F64 addition order inside each row are
unchanged. Launch costs are timed. No external runtime, persistent pool,
core changes in the checkout, or second concurrent generation.

Build the archive as documented in the lab. Enforce the address limit
on device, sample the actual process, keep the same reference IDs, retain
per-trial packets, halt the sweep on a warning or error. Verify the
single-thread control before interpreting multi-thread results.
