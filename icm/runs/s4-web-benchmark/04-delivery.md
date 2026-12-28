# Prepared for review

`feature/tg-012-web-benchmark` contains [the standalone report](../../../docs/WEB.md#local-performance-report)
at `45ee0b1` after [#46](https://github.com/jeremienunez/tacosGPU/pull/46).
[Validation](03-validation.md) supports the two S4 measurement items in
[TODO](../../../TODO.md#s4--offline-web-demo). The progress source keeps
its original task IDs and weights. The HTML remains a local build artifact.
No publication or release is claimed.

Next, compare a 128-token input on both desktop GPUs with matched
sampling, KV precision, input IDs and a native replay. Separate first-token
and decode results. Revisit mobile once a device is available.
