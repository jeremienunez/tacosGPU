//! TacosGPU experimental dependency-free kernel core.
//! The internal `PackedMatrix` formats are NOT GGUF quantization identifiers.
//! `Gguf` reads the directory of a GGUF v3 file; `Q1Matrix` views a Q1_0 payload.
//! `ModelBytes` counts, from that directory, the bytes that a model file fixes.
//! `rms_norm_f32`, `swiglu_f32`, `softmax_f32` and `add_f32` are the operators of the
//! reference path on one row of values; `sqrt_f32` and `exp_f32` serve them.
#![no_std]
#![forbid(unsafe_code)]

mod elementary;
mod gguf;
mod matrix;
mod memory;
mod operators;
mod q1;
pub use elementary::{exp_f32, sqrt_f32};
pub use gguf::{
    Gguf, GgufArray, GgufError, GgufLimits, GgufMetadata, GgufStrings, GgufTensor, GgufTensorType,
    GgufTensors, GgufType, GgufValue, GGUF_DEFAULT_ALIGNMENT, GGUF_MAX_KEY_BYTES,
    GGUF_MAX_NAME_BYTES, GGUF_MAX_RANK, GGUF_VERSION,
};
pub use matrix::{ActivationBlock, Format, PackedMatrix, GROUP_SIZE};
pub use memory::{KvStorage, MemoryPlan, ModelBytes, ModelRefusal, ModelShape, WorkingBytes};
pub use operators::{add_f32, rms_norm_f32, softmax_f32, swiglu_f32};
pub use q1::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

/// Typed failures: no allocation or panic is necessary on malformed input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidShape,
    RowOutOfRange,
    SizeOverflow,
    InvalidLength,
    InvalidCode,
    InvalidPadding,
    InvalidScale,
    InvalidEpsilon,
    NonFiniteInput,
    NonFiniteOutput,
    InsufficientMemory { required: usize, budget: usize },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
