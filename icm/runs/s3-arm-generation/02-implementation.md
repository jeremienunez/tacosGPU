# Paired generation in an isolated tree

[prepare.py](../../../research/oneplus/pairs/prepare.py) exports `f60b74e`
and changes only the seven Q1 call sites inside a block and the output
projection. The scalar tail in the four-row kernel remains untouched.
The [four-thread adapter](../../../research/oneplus/pairs/four.rs) shares
inputs and partitions output rows identically in both modes. One calling
thread plus three scoped threads per projection. Count block and head
calls and optionally hash each score row in the CLI for an untimed audit.

[run.py](../../../research/oneplus/pairs/run.py) alternates order over
eight pairs. The first pair computes all 128 score fingerprints. This
pair and the next two pairs are excluded from the five measured pairs.
[monitor.py](../../../research/oneplus/pairs/monitor.py) checks process,
affinity, cap and Android sensors. Each worker uses a fresh process. Stop
on failed checks. Keep raw packets, logs and samples outside Git.
