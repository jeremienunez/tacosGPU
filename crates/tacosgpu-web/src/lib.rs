//! Single-threaded backend for one dedicated worker.
//! - model admits the file and reads its directory, its vocabulary and its length.
//! - context counts and takes the rows of the context of the module.
//! - generation runs the existing tokenizer, greedy session and text decoder.
//! - prompt reads a text or a conversation and writes its tokens.
//! - resident plans device buffers for the optional WebGPU variant.
//! - device lends the model and accepts batches of GPU-selected IDs.
//! - worker owns the memory exposed only to the companion JavaScript module.
#![deny(unsafe_code)]

#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
mod context;
#[cfg(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown"))]
mod device;
#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
mod generation;
mod model;
pub mod prompt;
pub mod resident;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod worker;

#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
pub use context::Rows;
pub use model::{Bonsai, MODEL_BYTES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Failure {
    InvalidModel = 2,
    InvalidPrompt,
    InsufficientMemory,
    GenerationFailed,
    /// The context is not from 1 to the length that the file declares.
    InvalidContext,
    /// The backend holds another context, and only that one.
    UnsupportedContext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Stop {
    Limit = 0,
    Eos = 1,
}

fn row<T: Default + Copy>(count: usize) -> Result<Vec<T>, Failure> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(count).map_err(|_| Failure::InsufficientMemory)?;
    buffer.resize(count, T::default());
    Ok(buffer)
}

fn check_input(bytes: usize, limit: usize) -> Result<(), Failure> {
    if bytes == 0 || limit == 0 {
        return Err(Failure::InvalidPrompt);
    }
    Ok(())
}

/// Inspect both encoded and raw lengths. Never add two unchecked sizes.
/// The prompt and the quota are positive and fit `context` together: the
/// context is the only bound of a generation.
pub fn check_request(
    bytes: usize,
    tokens: usize,
    limit: usize,
    context: usize,
) -> Result<(), Failure> {
    check_input(bytes, limit)?;
    match tokens.checked_add(limit) {
        Some(end) if tokens != 0 && end <= context => Ok(()),
        _ => Err(Failure::InvalidPrompt),
    }
}
