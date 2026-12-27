pass

The [validation record](03-validation.md) retains the initial gap in ARM64
evidence and the subsequent native results for #31 and #32. Core checks
passed on x86-64, ARM64 and WASI. The pinned X10 and S12 runs passed on
both Linux architectures. The command check also rejects partial runs.
The x86-64 download failure on `4d84bde` is recorded separately.
Only a complete run on the latest head qualifies for integration.
A01 on a 4 GB ARM64 device remains open.
