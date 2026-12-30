# Validation · lab checks and OnePlus sessions

Checked the working tree on `d486957`, rebased on `826ec83`, on Linux
x86-64 with rustc 1.100.1 and Node 24.15.0. The phone was a OnePlus
CPH2747, Android 17, Chrome 159.0.8154.112.

## Baseline

- `check_bdd.py`: 128 mapped Rust tests, 11 future scenarios, 139 total.
  `check_layout.py`: 312 code files within 200 lines. `check_icm.py` and
  the three oracles passed.
- `cargo test --workspace --locked --offline`: 131 passed, 0 failed,
  24 ignored. WASI: 110 passed, 11 ignored. Release build and
  `wasm32-unknown-unknown` check passed.
- [Lab checks](../../../research/hybrid/check.sh): 3 Rust and 9
  Node/WASM tests passed.
- `scripts/tests/test_roadmap.py` passed. The roadmap stays at 104/138
  before and after the status text. No checkbox, weight or SVG changed.
- `git diff --check` passed.

## Phone sessions

The [phone record](../../../research/hybrid/ONEPLUS.md) gives the
protocol and the conditions of each day. BitGPU computed every token.

| Session | Model | Battery | Calls matching the reference | Median decode | Median first token |
| --- | --- | ---: | ---: | ---: | ---: |
| `20261230-022751` | 4B | 91% | 8 of 8 | 39.10 tok/s | 6,507.4 ms |
| `20261230-021056` | 9B | 84% | 8 of 8 | 17.66 tok/s | 11,913.8 ms |
| `20261229-181339` | 4B | 4% | 8 of 8 | 30.69 tok/s | 8,275.0 ms |

`python3 research/hybrid/replay.py` recomputes these medians from the
[exported rows](../../../research/hybrid/oneplus.csv). Its self-check
refuses a series short of one call and rows pooled across sessions.
The archive scripts that built the export passed on every session. The
harness wrote a wrong Chrome label on 29 December. The export corrects
it through an errata file kept with the archive; the raw files are
unchanged. No ADB reverse connection remained afterwards.

## Deviations

- Five launches gave no median: two pilots apart, a 9B session cut at
  its time bound, a host stop at 3% battery, a memory refusal and a
  stop at the former 95 °C limit. They are listed in the phone record.
- The owner changed the thermal rule on 30 December. The harness now
  waits for the phone to cool and stops only at Android thermal status
  4 or 2% battery. The GPU sensor reached 105.0 °C with status 0.
- On 30 December the 9B ran before the 4B, against the scoped order.
  Each model ran in a fresh worker after a cooldown.
- The 29 December figures were taken at 3–4% battery and are 18–22%
  lower. They are kept as a low-battery observation.

## Limits

Input IDs were prepared on the host, so phone tokenization and chat
templates are not covered. One phone, one complete session per model
and day. No native backend, no llama.cpp on the same phone, no
conversation quality, energy or endurance. The 27B was not attempted on
the phone. H01 and the mobile backlog items stay open.
