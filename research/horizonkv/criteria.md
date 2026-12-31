# Decision rule of the tiers probe

Written on 31 December 2026, before the first run of [tiers.py](tiers.py) on the model.
The owner then attached that run to the work on long contexts. At another length or on
another model the two recorded controls of rule 1 no longer exist: the 32-bit reference
and `kv8_g16` of the same run take their place, and the thresholds stay.

**Question.** At 512 positions, with every position still read, can one of the ideas of
HorizonKV give a cache smaller than the one the [edge study](../edge/RESULTS.fr.md)
nominated (8 bits, one scale per 16 values), or one of the same size that a kernel reads
with less work?

**Thresholds.** Those of the edge study, unchanged: over the pooled positions of two
texts, a top-1 agreement of at least 98.5% (1,009 of 1,024) and a mean KL of at most
0.002 nats, against the same weights with 32-bit activations and cache.

1. **Controls first.** On PO.md and FORMAT.md, `kv8_g16` must give again what the edge
   study recorded, 1,010 agreements and a mean KL of 0.000887, and `kv4` must give again
   789 agreements. Allowed gap: one position, and 2% on the KL, since the other
   conditions change the size of the matrix products. A larger gap means the harness
   differs: discard the run and say so.
2. **Smaller cache.** On PO.md and FORMAT.md, among the conditions that meet both
   thresholds, choose the smallest at 2,048 positions in [budget.csv](budget.csv). Break
   ties by lower mean KL.
3. **Same size, less work.** `kv8_t16` stores what `kv8_g16` stores, with its scales laid
   along the positions. It is retained for the kernel work of TG-015 if it meets both
   thresholds with a mean KL not above that of `kv8_g16`.
4. **Held-out texts.** Apply the choices of 2 and 3 unchanged to BDD.md and q1.rs. If a
   threshold fails there, keep `kv8_g16`. Do not select another winner on that pair.
5. **A pass only nominates.** 512 positions, four documents of the project, imposed
   tokens, and every query reads the rounded cache, the prompt included. The share of a
   far cache grows with the context: a longer context and free dialogue come before any
   default changes.

## Predictions, recorded before the run

The figures of error come from [rounding.csv](rounding.csv), on synthetic values.

- **`kv8_g128` fails the agreement.** It is the 8-bit record of HorizonKV, one scale per
  vector of 128. On normal values it loses 0.65% against 0.47% for `kv8_g16`, and the
  edge study already measured one scale per 32 values at 98.14%.
- **No 4-bit and no 3-bit condition passes.** `kv4`, `rot4`, `c4`, `hkv4`, `hkv3` lose
  9 to 18% on normal values, twenty times the control and more. No code of 4 bits loses
  less than 6.25% on such values. A rotation gains at most 1.9 times, on outliers.
  Centring gains what the mean weighs: the 4-bit conditions would need a mean vector
  about twenty times larger than what moves around it. HorizonKV measured 39 times on a
  model whose keys carry a bias; ours has none and normalises each key per head.
  Expected: `mean_over_spread` under 10 on every `BIAS` line.
- **`kv6` fails**: 2.2% of error, close to five times the control.
- **`near64_kv6`, `near64_kv4`, `near64_hkv4`: no prediction.** Working rule under test:
  the harm of a far cache is its error times the share of the weights of the attention
  that fall on it. With it, 6 bits pass if less than a fifth of the weights fall beyond
  the last 64 positions and the first 4, and 4 bits if less than a twentieth do. The
  `MASS` lines give that share; the `PLACES` lines say whether the loss grows with the
  position, as the rule expects.
- **`kv8_t16` passes**, with a mean KL at or under the control if the channels of a head
  are unequal (`channels` well above 1 on the `BIAS` lines), equal to it otherwise.
  **`kv8_t64`, `kv6_t16`: no prediction.**
