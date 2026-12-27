# TG-007 · Separate 30-minute endurance campaign

On feature/tg-007-generation at `690f9cb`, exercise the owner's attached
OnePlus using the existing [protocol](../../../docs/BENCHMARK.md) and
[driver](../../../scripts/benchmark_generation.py). Follow [PO](../../../docs/PO.md)
§8 and NFR-07, [backlog](../../../TODO.md#generation-benchmarks), and the
[previous measurements](../s2-generation/03-validation.md).

Use the pinned even-numbers fixture, CPU scalar greedy, 512 slots, up to 128
IDs or EOS per fresh process and verified RLIMIT_AS of 4,000,000,000 bytes.
For 1,800 seconds admit new trials and let the last finish. Track streamed
throughput, resident peaks, battery and available current Android sensors.
Use the first 30 minutes as the observation window. Check exits, cap and
repeatability against the prior replay. Distinguish process size from
physical RAM, sensor readings from GPU execution and estimates from evidence.
Do not alter engine or OS settings. No GPU inference, physical 4 GB A01,
T01, browser or energy acceptance. Preserve any interrupted or failed attempts.
