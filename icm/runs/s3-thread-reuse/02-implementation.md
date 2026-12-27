# TG-008 · One response, three helpers and the caller

The [isolated lab](../../../research/oneplus/reuse/README.md) at `3e73f1d`
uses a fresh export from the previous paired benchmark. The dispatch
choice changes how the four identical stripes run. The pool moves three
pairs of reusable scratch vectors through bounded channels. Scoped
helpers borrow the verified model file. On success the request timer
includes disconnect and joining. The model-load timer includes setup.
An early error also disconnects and joins. Production code is unchanged.

[Execution and analysis](../../../research/oneplus/reuse-run/compare.py)
at `1fbf430` retain the original audit, check the exact number of helpers
created and joined and separate the new paired speedup from the prior
1.627 tok/s. [Tests](../../../research/oneplus/reuse/tests.rs) compare
every word through uneven stripes, exercise the full vocabulary width,
repeated projections, unrelated storage, error return and unwinding.

Use the [build commands](../../../research/oneplus/reuse/README.md) and
run the [stage validation](../../03_validation/CONTEXT.md). The host
sanity check is a short correctness check. It cannot validate a gain on
the target. Input copies, output copies, scheduling and memory pressure
can outweigh the saved launches. No new A02 acceptance or default switch.
