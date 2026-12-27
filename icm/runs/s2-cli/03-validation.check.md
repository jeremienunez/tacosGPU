pass

The [native runs](03-validation.md#native-linux-checks) at `4e85fa2`
closed the original gap in ARM64 execution. L01–L05 and the invalid
stdin test passed on Linux x86-64 and ARM64. The workspace, oracle,
WASM and WASI checks passed. The [CLI scope](01-scope.md) leaves the
independent F32 comparison and physical device trial A01 open.
