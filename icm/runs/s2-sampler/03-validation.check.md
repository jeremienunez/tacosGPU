pass

The [validation record](03-validation.md) retains the original ARM64
failure and the subsequent native results for #31 and #32. Core checks
passed on x86-64, ARM64 and WASI. The pinned X10 and S12 runs passed on
both Linux architectures. The command check also rejects partial runs.
A01 on a 4 GB ARM64 device remains open.
