# Hybrid lab closed locally with OnePlus sessions

`feature/tg-013-hybrid-mobile` holds the importer, the lab and the
[phone record](../../../research/hybrid/ONEPLUS.md) on top of `826ec83`.
[Validation](03-validation.md) covers the lab checks and one complete
session per model. The commits are local. Nothing is pushed and no
review is open. No model file, raw log or conversation entered Git.

What the branch establishes: the Rust/WASM importer streams the 4B and
9B PTQ1_0 files to a phone, and the combined path with BitGPU compute
returns the desktop IDs at 39.10 and 17.66 tok/s. What it leaves open:
any hybrid computation by TacosGPU itself, phone tokenization, a native
backend, the comparison with other engines and H01.

Status text changed in the [device matrix](../../../docs/DEVICES.md),
the [backlog](../../../TODO.md#mobile-scaling-experiments), the
[lab README](../../../research/hybrid/README.md) and the
[changelog](../../../CHANGELOG.md). No checkbox was ticked.

## Next

Open the hybrid core run on its own branch from this one. Read the
hybrid files in the Rust engine and compute the 2B model on CPU as the
exact reference, then 4B and 9B, before the GPU path. Record the 1.7B
outputs first so that later work can be compared with them. Measure the
other engines on the same phone under the rule of 30 December.
