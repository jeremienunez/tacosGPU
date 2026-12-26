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

## Interleaved GGML Q1_0 payload

`Q1Matrix` accepts the exact little-endian payload of one 2D GGML type 41 tensor. The caller must supply the file range and logical shape with GGUF dimension 0 as columns and dimension 1 as rows. The [GGUF directory reader](GGUF.md) provides both from a validated file. Model execution is a separate milestone.

Each contiguous group of 128 columns takes 18 bytes. A binary16 scale precedes 16 sign bytes. Bit 0 of the first sign byte controls column 0. A set bit yields +d and an unset bit yields −d. Rows must be a nonzero multiple of 128 columns wide. The scale can be any finite binary16 value. The implementation rejects NaNs and infinities. A borrowed matrix view retains the single raw layout and validates dimensions, length and scale fields before use.

`decode_row` fills the caller's row buffer. `gemv_f32` reads the packed blocks directly: each weight times its value is a 32-bit product, the products are added in column order in a 64-bit sum, and the sum is rounded once to 32 bits. The Q11–Q14 tests exercise synthetic inputs whose sums are exact. The [block page](BLOCK.md) defines that product, holds it word for word against a second writing on a small model (B01, B02), and compares one block of the pinned file with another engine (B07).

Pinned upstream ggml-org/llama.cpp references

- [Tensor type](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/include/ggml.h#L260)
- [Block definition](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/src/ggml-common.h#L198-L203)
- [Element ordering and dequantization](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/ggml/src/ggml-quants.c#L422-L441)
