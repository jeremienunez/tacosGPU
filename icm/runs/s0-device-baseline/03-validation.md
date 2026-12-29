# S0 · Archived OnePlus observations and memory accounting

Validated `acb1ce6` against `7137e70` on 29 December 2026 on Linux
x86-64, Python 3.14.4, Rust 1.100.1 and Node 24.15.0. No fresh device
request or generation. No raw text, serial number or weight file was added.

## Evidence

- Rehashed the local pinned GGUF and matched it to the native, WASM and
  paired Adreno metadata. All used CPH2747 SM8850 with Android 17.
  The three browser paths used Chrome 159.0.8154.112. Verified the
  [control](../../../web/gpu/tests/workload.mjs) against both paired
  campaign manifests and the WASM fixture selection.
- All nine native and nine SIMD outputs agreed token for token.
  All 36 paired GPU observations had the same digest, 15 inputs, 128
  outputs and a limit stop. The [six series](../../../research/baseline/README.md)
  retain four excluded calls each, leaving 30 measured calls.
  The common list error remains. GPU logs contain hashes, not raw IDs.
- Recomputed decode from the native durations and 45 browser offset
  arrays. Verified TTFT, decode and request time for the 36 paired
  entries against the original CSV within 0.00001 in each reported unit.
  `python3 research/baseline/summary.py` reproduced all six median rows.
  `python3 research/baseline/test_summary.py` passed three tests including
  failure cases for missing, duplicated, mismatched and nonfinite values.
- `python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv`
  reproduced all 11 lines. The 25% allowance is 60,589,288 bytes.
  F32 KV adds 117,440,512 bytes. The four-thread ledger has 15,768,192
  other bytes beyond tensors and KV. This verifies the arithmetic only.
- Only `kv-decision` and `device-baseline` changed state. All 44 IDs,
  stages and weights match the base. S0 goes from 23/28 to 27/28, the
  MVP from 100/138 to 104/138. The inventory, A01, A02, W03 and endurance
  checks remain open. No result was inferred for untested hardware.

## Regression checks

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
BDD, Python oracles, ICM, layout, workspace (130 passed, 23 ignored),
WASI (110 passed, 11 ignored), release build and wasm32 check. All six
roadmap tests passed. Both previews reproduced byte for byte and the
live URLs are unchanged. Checked local links and the diff.

In `research/edge/paper`, `python3 tables.py --check` and
`latexmk -pdf -interaction=nonstopmode -halt-on-error main.tex` with
a separate output directory passed. Seven pages, no undefined references,
missing characters or overfull boxes. No PDF committed.
