pass

The [native checks](03-validation.md#native-linux-checks) at `83a947c`
closed the initial ARM64 gap. Both Linux runners passed S13 on all
8,645,133 scores with identical maxima and decisions. S14 passed on both
runners, WASI and Rust 1.81. The full llama.cpp comparison passed locally
on x86-64. A01 remains a separate physical device trial.
