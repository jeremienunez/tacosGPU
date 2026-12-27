# Short OnePlus sweep

For matched full-generation tests with the ARM candidate, see the [paired experiment](pairs/README.md).

This is a local experiment on a copy of the TG-007 worker at `b7a4606`.
The checkout's core stays dependency-free and no_std. The copy explicitly
links std for scoped threads. No production feature or GPU dispatch is added.

- [prepare.py](prepare.py) exports a private copy and wraps the baseline
  `gemv_f32` with a call to the experiment. The serial implementation is
  retained under the name `serial`.
- [parallel.rs](parallel.rs) partitions a matrix by output row. The calling
  thread does one stripe and launches at most three others. Each dot product
  keeps its original order, scales and rounding. Each call includes spawning,
  synchronization and load imbalance. There is no long-lived thread pool.

This experiment measures **one generation**. Each new process has one
model, one session and one bounded cache. Larger capacity reserves more KV
space. The prompt stays at 15 tokens and the output quota at 8. This does
not measure attention over a filled 2048-token context. One sample per
setting is an exploratory observation. Keep endurance and A02 separate.

## Reproduce

From the repository root use the verified model, USB device and Android
linker settings in the [generation guide](../../docs/BENCHMARK.md). Use a
fresh directory outside the repository. The archive needs Git history
containing the pinned commit, Python 3, tar and Rust 1.81 or later.

```bash
set -euo pipefail
tmp=$(mktemp -d)
python3 research/oneplus/prepare.py "$tmp/src"
export CARGO_TARGET_DIR="$tmp/build"
(
  cd "$tmp/src"
  cargo test --locked --offline -p tacosgpu-core --lib q1::parallel
  cargo build --locked --offline --release -p tacosgpu-bench --bin generation \
    --target aarch64-linux-android
)
bin="$tmp/build/aarch64-linux-android/release/generation"
python3 -c 'import sys; sys.path.insert(0,"scripts"); from generation.workload import case; sys.stdout.buffer.write(case("even-numbers").text)' > "$tmp/input"
echo "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3  $TACOSGPU_BONSAI_GGUF" | sha256sum -c
d=$(adb -d shell -T 'umask 077; mktemp -d /data/local/tmp/tg007.XXXXXXXX')
[[ "$d" =~ ^/data/local/tmp/tg007\.[A-Za-z0-9]{8}$ ]]
trap 'adb -d shell "cd $d && rm -f generation model && cd / && rmdir $d"' EXIT
adb -d push "$TACOSGPU_BONSAI_GGUF" "$d/model"
adb -d push "$bin" "$d/generation"
adb -d shell "cd $d && chmod 600 model && chmod 700 generation"
for pair in 1-512 2-512 2-1024 4-1024 4-2048 4-512; do
  n=${pair%-*}
  slots=${pair#*-}
  adb -d shell -T "cd $d && ulimit -v 3906250 && export TG_THREADS=$n TACOSGPU_CAP_4GB=1 && exec ./generation model $slots 8" \
    < "$tmp/input" > "$tmp/$pair.json" 2> "$tmp/$pair.ids"
  python3 - "$tmp/$pair.json" "$tmp/$pair.ids" <<'PY'
import json, sys
from pathlib import Path
sys.path.insert(0, "scripts")
from generation import report, workload
packet = json.loads(Path(sys.argv[1]).read_bytes())
reference = workload.case("even-numbers")
row = dict(cap_4gb=True, file_cache_bytes_before=None, max_new_tokens=8)
report.check(row, packet, reference)
if Path(sys.argv[2]).read_text().splitlines() != [f"token {i}" for i in reference.expected]:
    raise SystemExit("stream mismatch")
print(sys.argv[1], row["decode_tps"], row["rss_peak_bytes"])
PY
done
```

For the recorded trial, a separate host observer sampled the current
Android thermal HAL readings, battery, process status and limits at about
1.5 s intervals. It checked the process graphics accounting once per
configuration. Monitor from another terminal with `adb -d shell dumpsys
thermalservice`, `adb -d shell dumpsys battery` and the worker's
`/proc/PID/status` and `/proc/PID/limits`. Preserve the distinction
between RLIMIT_AS (4,000,000,000 virtual bytes), resident memory and
phone RAM. Stop on missing capacity, a thermal warning or a mismatch.
