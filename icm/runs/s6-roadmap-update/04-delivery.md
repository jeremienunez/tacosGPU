# TG-012 · Device evidence and mobile plan ready for review

Branch `feature/tg-012-roadmap` targets `main` after
[#59](https://github.com/jeremienunez/tacosGPU/pull/59) at `423f39e`.
The [previous mobile plan](../s6-scale-evaluation/04-delivery.md)
entered this branch at `9296ecc`. The [validated update](03-validation.md)
at `c203618` connects the [device matrix](../../../docs/DEVICES.md),
[desktop controls](../../../research/scaling/README.md) and
[mobile backlog](../../../TODO.md#mobile-scaling-experiments).

The 1.7B implementation and publication workflow are unchanged. No
hardware test or experimental runtime ships with this documentation.
H01 still requires a 2B state comparison. When mobile testing resumes,
check memory and binding limits for the 4B on OnePlus before any upload.
Record refusal or correctness before moving to 9B. Keep 27B layer
placement and MoE expert caching separate.
