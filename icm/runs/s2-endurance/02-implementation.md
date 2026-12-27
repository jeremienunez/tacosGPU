# Execution plan

No engine or benchmark code change. Use the existing sustained profile,
ADB deployment and per-trial cap check from [TG-007](../s2-generation/02-implementation.md).
Run the driver with `--adb --cap-4gb --profile sustained --context 512
--max-new-tokens 128 --prompt-id even-numbers`. Timestamp the stderr trial
markers and token arrivals on the host. Poll the active worker's status
and limits, /proc/meminfo, dumpsys battery and the current temperature
section of dumpsys thermalservice. Keep counters, snapshots and exports
outside the repository. Check each trace against its final packet. Compare
device-clock rates separately from the wall-clock observation window.
