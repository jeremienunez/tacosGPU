# Chrome Android · Bonsai 1.7B · 2026-12-27

Measured [TG-010](../../../docs/WEB.md) at `dd30a2d`. The physical device
was a OnePlus CPH2747 SM8850 with Android 17 and Chrome
159.0.8154.112, in the foreground on USB power. The browser reported
eight logical processors. One dedicated Web Worker executed SIMD128
on the CPU with default scheduling. The build used the default 512 MiB
linear memory bound. There was no GPU inference or native CPU pinning
in this web test.

| Verified input | SHA-256 |
|---|---|
| Pinned Q1_0 GGUF | `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3` |
| SIMD module | `655612041a4731cfc840f3acf9a946809ba68fd9e7cd16035cea3c127ced9924` |
| 128 IDs as space-separated decimal integers | `d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4` |

The [method](02-implementation.md) uses the same public prompt and context
as the [native comparison](../s3-arm-default/03-validation.md). USB transfer
took 6.431 s and module and model loading took
1.915 s once. Each row starts after both.
Each of nine calls produced 128 IDs, reached Limit and matched the native
ID list and UTF-8 output exactly. The known omission of 58 remains.
The tab stayed visible with its screen wake lock held. The page timer
continued to advance. No extra response was discarded.

## Results

| Run | Phase | Decode tok/s | TTFT ms | Request ms | Sampled peak CPU °C |
|---:|---|---:|---:|---:|---:|
| 1 | first | 1.78689 | 7386.6 | 78460.0 | 51.7 |
| 2 | warmup | 1.78122 | 7442.4 | 78742.0 | 54.4 |
| 3 | warmup | 1.78586 | 7420.2 | 78534.4 | 54.0 |
| 4 | warmup | 1.77027 | 7425.6 | 79166.1 | 55.6 |
| 5 | measured | 1.77065 | 7375.3 | 79100.7 | 57.9 |
| 6 | measured | 1.78492 | 7405.5 | 78557.3 | 54.8 |
| 7 | measured | 1.31740 | 7422.7 | 103824.5 | 56.0 |
| 8 | measured | 1.07652 | 15008.6 | 132987.0 | 90.3 |
| 9 | measured | 1.06698 | 14981.1 | 134013.6 | 59.0 |

Only the last five runs of each series contribute. MAD is the median
absolute deviation from the median.

| Metric | Chrome | Chrome MAD | Native | Native MAD |
|---|---:|---:|---:|---:|
| Decode tok/s | 1.31740 | 0.25042 | 2.65577 | 0.01406 |
| First token, ms | 7422.70 | 47.40 | 4040.42 | 19.60 |
| ms per token | 759.07 | 178.15 | 376.54 | 1.98 |
| Whole request, s | 103.825 | 25.267 | 51.859 | 0.219 |
| Whole request tok/s | 1.23285 | 0.27772 | 2.46822 | 0.01047 |

The Chrome decode difference was -1.338 tok/s
(-50.39%). The median 128-token request took
51.97 s longer. The native reference used
four threads on cores 4–7, a 4 GB virtual address limit and a new process
each time. Chrome reuses one loaded worker and times callbacks on the page.
The result compares the two deployed paths. Thread count, worker messaging,
setup and scheduling differ. No isolated WebAssembly penalty is inferred.

There were 296 ADB samples. The maximum CPU reading was
90.3 °C, the battery ranged from 28.4
to 32.2 °C and the highest Android thermal status
was 0. Sampling cannot exclude transient peaks or clock
changes. Room temperature, background load, process RSS and energy were
not measured. This run used USB loopback for local transfer and result
collection. It did not test a disconnected device or browser cancellation.

## Late-run slowdown

During measured pass three (run seven), the first 16 output intervals
averaged 1.831 tok/s, the last 15 averaged 0.904 tok/s. All observations
remain in the statistics. Android reported Battery Saver on since
December 24, before both series. No device power setting was changed.
Frequency sampling began after the slowdown. At 20:33:31 local time the
reported scaling limits were 2,361,600 kHz on cores 0–5 and 1,862,400 kHz
on cores 6–7, below hardware maxima of 3,628,800 and 4,608,000 kHz.
These group limits varied in subsequent samples. A CPU sensor briefly
reached 90.3 °C during run eight, with battery temperature 31.4 °C. That
peak came after the throughput drop. These observations do not identify
where the worker ran or why its throughput fell.

## Checks

A first workspace test found an incompatible cached Rust artifact
(E0514). Repeating in a fresh `CARGO_TARGET_DIR` with Rust 1.93.1
succeeded. The rebuilt JS, declarations and both WASM modules were
byte-identical to the files used for this test. The [stage baseline](../../03_validation/CONTEXT.md)
passed on Linux x86-64. Host workspace tests passed 124 with 21 ignored.
WASI core passed 107 with 11 ignored. W06 passed on WASI, as did SIMD128
Q15 and Q16. The integration scripts also verified the following.

```sh
cargo test --locked --offline -p tacosgpu-web --target wasm32-wasip1 --test worker
RUSTFLAGS="-C target-feature=+simd128" cargo test --release --locked --offline -p tacosgpu-core --target wasm32-wasip1 --test q1_panel
scripts/build_web.sh
node web/tests/module.mjs
```

The local analysis rejected 15 deliberately damaged records and recomputed
all nine rates from the exported 1,152 token offsets and intervals.
No production source changed during this measurement.
