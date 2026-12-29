# TG-002 · S0 update ready for review

`feature/tg-002-device-baseline` targets `main` at `7137e70` after
[#60](https://github.com/jeremienunez/tacosGPU/pull/60).
[Validation](03-validation.md) covers the [KV decision](../../../docs/MEMORY.md#nfr-03-and-the-kv-cache)
and the [shared OnePlus workload](../../../research/baseline/README.md).
The 15-ID GPU campaign predates the 128/384-ID comparison cited in #60.
No rerun was needed. Publication of the live graphics follows a merge.

The remaining S0 task is the [device inventory](../../../docs/DEVICES.md#remaining-evidence).
Record actual RAM, OS, browser and adapter limits on the next available
modest device. Keep likely compatibility separate from verified execution.
