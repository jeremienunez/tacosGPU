# OnePlus 15 · Ternary Bonsai 2

The lab runs a Rust/WASM importer and the BitGPU hybrid compute graph.
**BitGPU computes every token below.** This is a test of the combined
path. The default CLI and browser worker still serve the pinned 1.7B
Q1_0 model. No TacosGPU hybrid engine result follows from this page.

## Results

Same 128 prepared input IDs, 128 generated IDs, greedy, context 512.
Each row is one session: three warm-ups, then five timed calls. Every
call returned the IDs of the desktop RTX reference.

| Day | Model | Battery at start | Decode, median | First token | Prefill | Peak GPU sensor | Peak surface |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 Dec 2026 | 4B | 91% | 39.10 tok/s | 6,507.4 ms | 19.67 tok/s | 105.0 °C | 37.53 °C |
| 30 Dec 2026 | 9B | 84% | 17.66 tok/s | 11,913.8 ms | 10.74 tok/s | 102.7 °C | 38.17 °C |
| 29 Dec 2026 | 4B | 4% | 30.69 tok/s | 8,275.0 ms | 15.47 tok/s | 76.0 °C | 36.06 °C |

**The two days are different conditions.** On 29 December the phone
ran at 3–4% battery and its GPU sensor stayed under 77 °C. On 30
December, above 80% and charging, the 4B decoded 27% faster and the
sensor passed 100 °C. The 9B has no complete series on the first day;
its five valid calls there gave 14.0–14.9 tok/s, against 17.6–17.8.
The phone was probably limiting power at low charge. That cause is not
established: the power settings of 29 December were not recorded. On
30 December low-power mode was off and the OnePlus high-performance
setting was on. Android reported thermal status 0 in every session,
including at 105 °C. Treat the first day as a low-battery observation.

Sessions without a median:

| Day | Model | What happened |
| --- | --- | --- |
| 29 Dec | 4B, 9B | One pilot session each, two calls: 32.09 and 14.20 tok/s. |
| 29 Dec | 9B | Five valid calls, two of them timed (14.39 and 14.55 tok/s). The session then reached its 360-second bound during a cooling pause. The surface had peaked at 37.59 °C. |
| 29 Dec | 9B | Ended by the host during the first cooldown at 3% battery, before any generation. |
| 30 Dec | 9B | Refused before transfer: 3.35 GB available for 3.63 GB required. Other apps held the memory. |
| 30 Dec | 9B | Stopped after 30 seconds by the harness's 95 °C limit, at 97.3 °C, before a result. |

## Protocol

Use the [model pins](models.json), [importer](loader.mjs) and
[worker](worker.mjs) with the pinned module in [the adapter](adapter.mjs).
The phone was a CPH2747, SM8850, Android 17, Chrome 159.0.8154.112.
WebGPU reported hardware Qualcomm adreno-8xx, 2,147,483,648 bytes per
buffer and 2,147,483,644 bytes per storage binding. The harness changed
no affinity and no performance setting. On 30 December the phone
charged over USB with the screen kept on.

1. Check the SHA-256 digest and byte size of each file on the host.
   Check the external module, WASM, per-model manifest and auxiliary
   digests against the [desktop campaign](../scaling/README.md).
2. Serve the fixed assets and the GGUF stream on loopback over an ADB
   reverse connection. Load one file per fresh worker. Before transfer,
   require the fixed plan plus 320 MiB of workspace and a 768 MiB
   reserve to fit Android MemAvailable: 2.36 GB for 4B, 3.63 GB for 9B.
   No copy of the GGUF was installed on the phone.
3. Greedy generation, INT8 activations, F32 KV, 512 slots, up to 128
   new tokens or EOS, no prefix reuse. Input SHA-256
   `7f4f92712037f2dc7d3ed5e3db0cfbf2143ac8031bfde9f345e2009d4e8e3400`,
   output SHA-256
   `6479eba993626ad96bab60f4d2217808a30d34fa4fc00af5c47309296c72bbde`,
   over decimal IDs separated by one ASCII space, without a newline.
4. Keep Chrome visible. Poll the Android sensors about once per second,
   including setup and pauses. Before each call, wait for thermal
   status 0, a GPU sensor under 75 °C and a surface under 36.5 °C.
5. The first-token clock starts at the generation request. Decode
   divides 127 intervals by the time from first to last token. Prefill
   uses the runtime's prefill time. The request timer excludes USB load,
   page setup and waits. Medians use the five timed rows of one session.

### What changed on 30 December

The owner asked for real-use conditions after the two failed launches
above. Cached background apps are closed before each session
(`adb shell am kill-all`). The harness no longer stops on a
temperature: the phone manages its own heat, and a throttled rate would
be reported as measured. It still waits before each call (step 4) and
would stop at Android thermal status 4 or at 2% battery. Neither
happened. On 29 December it stopped at a 95 °C GPU sensor, a 38 °C
surface or thermal status 2.

## Replay

```sh
python3 research/hybrid/replay.py
```

The script checks [the exported rows](oneplus.csv) of the pilot and
complete sessions and recomputes each median. It refuses a series
short of one call and rows pooled across sessions. The raw time
series and the phone harness stay in the local archive.

## Limits

- Input IDs were tokenized on the host. Output IDs were decoded and
  compared on the host. Phone tokenization and free chat prompts are
  not covered.
- Short trials on a numerical sequence. No conversation quality,
  energy or 30-minute endurance result.
- One phone, one complete session per model and per day. GPU frequency
  is not readable without root, so throttling can only be inferred
  from the rate. The five timed rates stayed within 2.5% in each session.
- The buffer counter covers explicit WebGPU requests only: 1.44 GB for
  4B and 2.73 GB for 9B. Driver, Chrome and system memory are separate.
- The independent 2B state checks of H01 are not part of this lab.
