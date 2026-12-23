//! TacosGPU experimental dependency-free kernel core.
//! Internal formats are NOT GGUF quantization identifiers.
#![no_std]
#![forbid(unsafe_code)]

mod matrix;
mod memory;
pub use matrix::{ActivationBlock, Format, PackedMatrix, GROUP_SIZE};
pub use memory::MemoryPlan;

/// Typed failures: no allocation or panic is necessary on malformed input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidShape,
    SizeOverflow,
    InvalidLength,
    InvalidCode,
    InvalidPadding,
    InvalidScale,
    NonFiniteInput,
    NonFiniteOutput,
    InsufficientMemory { required: usize, budget: usize },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
