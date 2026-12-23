# Follow-up decision rule

On the first two 512-position texts, uniform Q8/32 misses the 98.5% top-1
agreement target even though its mean KL is below 0.002. Test smaller
symmetric scale groups (16, 8, 4) and isolating key vs value precision
(one FP16 stream and the other Q8/32). Keep both controls and the same weights,
position encoding, input IDs and batch protocol.

1. Choose the smallest KV payload satisfying both PO thresholds on the pooled
   positions from PO.md and FORMAT.md. Break equal-size ties by lower mean KL.
2. Apply that choice unchanged to BDD.md and q1.rs. If either pooled criterion
   fails, keep FP16 as the default. Do not select another winner on that pair.
3. Report both runs, including individual sequences, and disclose that four
   related project documents do not estimate general task quality. Meeting
   these proxy gates only nominates a candidate for wider tests.
