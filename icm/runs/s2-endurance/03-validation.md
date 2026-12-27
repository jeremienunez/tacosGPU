# Endurance interrupted by owner redirection

On device CPH2747 at `b7a4606`, 2026-12-27 15:41:22–15:47:53 UTC,
the sustained profile ran for 391.12 s. One complete 128-ID session
at 0.48288 decode tok/s, 0.58292 prefill tok/s, 27.824 s TTFT and
375,377,920 bytes process VmHWM. All IDs agree with the prior scalar
replay. At the owner's request the single-thread campaign stopped during
trial 2 after 33 more IDs. SIGTERM was sent only to the verified temporary
worker. Exit 143 was recorded and its staging directory removed.

39 samples around 10 s apart showed a peak 375,431,168 resident bytes,
no process swap, the 4,000,000,000-byte address limit, status 0 on the
Android thermal service, CPU sensor maximum 54.8 °C and battery 29.7–30.2 °C.
All six Android graphics snapshots attributed zero graphics RSS to this
worker. A GPU temperature reading is not evidence of GPU inference.

Local BDD, oracles, ICM, layout, driver and roadmap tests passed. Workspace
test, release build, wasm32-unknown-unknown check and WASI tests passed
offline. No endurance acceptance. The owner requested short graduated
CPU and RAM trials instead.
