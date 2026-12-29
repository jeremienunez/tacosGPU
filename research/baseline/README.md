# S0 · OnePlus 15 reference workload

All four paths ran the same [15-token control](../../web/gpu/tests/workload.mjs)
on the OnePlus CPH2747 (SM8850, Android 17). The browser was Chrome
159.0.8154.112. Each run used the pinned [Bonsai 1.7B Q1_0](../../docs/MODEL.md)
file, greedy generation, F32 KV, 512 slots and a limit of 128 new tokens.
All 54 observations reached the limit with identical output IDs. They
include the same mistake in the sequence, skipping 58. This establishes
replay agreement for one fixture. It cannot establish general quality.

## Medians after warm-up

| Campaign | Path | Activations | First token, ms | Decode, tok/s | Request, ms |
| --- | --- | --- | ---: | ---: | ---: |
| 27 Dec | Native ARM64, four threads | F32 | 4,040.42 | 2.65577 | 51,859.21 |
| 27 Dec | Chrome WASM SIMD, one worker | F32 | 7,422.70 | 1.31740 | 103,824.50 |
| 28 Dec · 1 | TacosGPU WebGPU, generic lab | INT8 | 64.80 | 78.78901 | 1,676.00 |
| 28 Dec · 1 | BitGPU | INT8 | 193.00 | 99.57660 | 1,478.30 |
| 28 Dec · 3 | TacosGPU WebGPU, four-lane lab | INT8 | 59.10 | 127.24176 | 1,057.20 |
| 28 Dec · 3 | BitGPU | INT8 | 191.60 | 98.34288 | 1,484.70 |

Each series has one first call, three warm-ups and five timed calls.
Loading is excluded. Decode spans the 127 intervals between tokens 1 and
128. The last column measures the full request separately. Browser times
include delivery of batches to the page.

- [Native](../../icm/runs/s3-arm-default/03-validation.md) used fresh
  processes on cores 4–7 under a 4 GB virtual address limit.
  [WASM](../../icm/runs/s4-mobile-generation/03-validation.md) reused a
  worker. Browser scheduling and power conditions differed.
- [Adreno](../../icm/runs/s6-adreno/03-validation.md) ran two paired
  experiments with alternating engine order. Compare only within the
  same campaign. BitGPU received prepared IDs. TacosGPU also tokenized
  the text. The generic profile decoded more slowly than BitGPU.
  The four-lane profile decoded faster. Campaign 2 had no paired control.
- The CPU and GPU trials used different activation precision and were
  recorded on different days. Do not infer a CPU/GPU speedup, energy
  efficiency or sustained rate. A01, A02, W03 and the 30-minute checks
  remain open. No result here covers an untested device.

## Recheck without a phone

Run these commands from the repository root with Python 3.

```sh
python3 research/baseline/test_summary.py
python3 research/baseline/summary.py
```

[oneplus.csv](oneplus.csv) records the six series in table order.
The suffix on each GPU name identifies the paired campaign. The
[summary](summary.py) checks run identity, phases, the recorded output
digest, stop, timing consistency and the original [Adreno rows](../prefill/oneplus.csv)
before taking medians. Hashes cover decimal IDs separated by one ASCII
space, with no trailing newline.

| Item | SHA-256 |
| --- | --- |
| GGUF | `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3` |
| 15 input IDs | `bcfbdb3f4672c6ff7109e696990689fdd6a06f710b1c5a477c10df9dbe152b81` |
| 128 output IDs | `d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4` |

The [archive audit](../../icm/runs/s0-device-baseline/02-implementation.md)
checked native and WASM IDs and the digests recorded in the GPU harness.
The CSV supports offline reduction. It does not contain prompts or raw ID
sequences and cannot independently recreate the original device run.
