# Internal packed matrix contract, v0

This is a deliberately small synthetic format for kernel experiments. It is not a serialization format, a GGUF tensor type, or a full model loader.

- Matrix is R × C, row-major, both dimensions nonzero. Buffer lengths are exact.
- Binary: eight weights per byte, low bit first. 0=-1, 1=+1. Row stride ceil(C/8).
- Ternary: four weights per byte, low two bits first. 00=0, 01=+1, 10=-1, 11=reserved/error. Row stride ceil(C/4).
- Last-byte unused high bits must be zero. Do not interpret binary padding as an extra -1 weight.
- One f32 scale per 32 weights, row-major, final partial block included. Scales must be finite and nonnegative. They are borrowed typed f32 slices, not raw file bytes. A GGUF adapter must implement its own endianness and scale/block semantics.
- Activations may be f32 or caller-supplied int8 with one f32 scale per 32 values. No runtime quantizer has been implemented.
- F32 reference: for each group, accumulate sum(sign_code × input) in f32, multiply by weight scale, add in group order.
- I8 reference: accumulate exact signed i32 dot per ≤32 elements. Then calculate (dot × weight_scale) × activation_scale in f32, add in group order. i8 -128 is supported, max absolute block dot 4096.
- Popcount path: 8 planes encode activations as two's complement. Coefficients [1,2,4,8,16,32,64,-128]. Ternary dot is the signed count difference between positive and negative masks per plane. Binary dot = 2 × positive_dot − activation_sum. Both use the same group scaling order as integer reference.
- Caller owns workspace/output; all dimensions and scales are validated. Numerical overflow returns NonFiniteOutput; partial outputs on overflow must be discarded.
- No unsafe code or allocation in the core. MemoryPlan totals component estimates via checked arithmetic; admission is not a guarantee of OS/GPU capacity.
