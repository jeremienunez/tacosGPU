# Default native generation ready for review

The [native branch](https://github.com/jeremienunez/tacosGPU/tree/feature/tg-008-arm-default) starts at the [#40 merge](https://github.com/jeremienunez/tacosGPU/pull/40)
on `5fccffa`. Verified the published tip `2a11388` on 2026-12-27.
The [review](https://github.com/jeremienunez/tacosGPU/pulls?q=is%3Apr+head%3Afeature%2Ftg-008-arm-default) targets main. See the [native guide](../../../docs/NATIVE.md),
[implementation](02-implementation.md) and [validation](03-validation.md).
The workspace CLI and generation benchmark share the same selection and
worker lifetime. Existing core callers can keep the scalar reference.
No external dependency, unsafe block, GPU path or persistent thread pool
across unrelated requests.

On the OnePlus the automatic path used four threads. Median decode was
2.656 tok/s at 512 slots, with all 128 output IDs preserved and a
separate score fingerprint check. A single device and short prompt do
not establish a new speedup. The nominal 4 GB ceiling was per process.
The weighted roadmap, A01 and A02 remain unchanged.

Next, compare longer inputs and a compatible llama.cpp configuration on
one device, recording energy only when measured.
