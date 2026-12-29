# TG-002 · Audit of the archived control

The [previous handoff](../s6-roadmap-update/03-validation.md) correctly
identified the longer KV comparison but missed the earlier 15-ID
[Adreno control](../s6-adreno/03-validation.md). The [device matrix](../../../docs/DEVICES.md)
now links both. No phone run is needed to reconstruct the S0 baseline.

- Compared the default [browser workload](../../../web/gpu/tests/workload.mjs)
  with the archived input manifest, including prompt, token IDs and
  expected digest. Checked the model digest against the local GGUF.
  Both paired campaigns served the same input manifest and BitGPU module.
- The [native](../s3-arm-default/03-validation.md) archive provided the
  nine standard four-thread benchmark packets. The [SIMD](../s4-mobile-generation/03-validation.md)
  archive provided nine calls in one worker. Compared their 128 IDs
  directly and hashed decimal IDs separated by a single space.
- The Android harness computed the output digest before recording each
  GPU call. Checked the reported hash, input and output lengths, visibility,
  limit stop, adapter, precision and increasing order of paired rounds.
  Recomputed intervals from the 128 arrival offsets per call and compared
  the two paired campaigns with [the original CSV](../../../research/prefill/oneplus.csv).
  The unpaired pilot and longer inputs are outside this baseline.
- The [combined rows](../../../research/baseline/oneplus.csv) preserve
  first calls, warm-ups and timed rounds without raw IDs. Run
  `python3 research/baseline/test_summary.py` and
  `python3 research/baseline/summary.py` to validate and reduce them.
  Native decode uses the recorded duration. Browser decode uses the
  last arrival minus the first. All rates use 127 intervals.

The [PO](../../../docs/PO.md), [memory guide](../../../docs/MEMORY.md),
edge study and paper report KV outside the NFR-03 ratio. Keep all nine
ledger entries and the CLI admission logic. The 25% denominator remains
the original tensor bytes including scales. No acceptance or allocation
code changes. Refresh both local previews with the existing generator.
