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

/// Why a generation ended: the first of these that came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Stop {
    /// The quota is given whole.
    Limit = 0,
    /// The model ended its text.
    Eos = 1,
    /// The model chose another token, and the context has no place for it.
    Context = 8,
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

/// Inspect both encoded and raw lengths. The prompt and the quota are
/// positive, and the prompt fits `context` alone. A quota larger than the
/// room that it leaves is no fault: the generation stops at the end of the
/// context, its only bound, and says so.
pub fn check_request(
    bytes: usize,
    tokens: usize,
    limit: usize,
    context: usize,
) -> Result<(), Failure> {
    check_input(bytes, limit)?;
    if (1..=context).contains(&tokens) {
        Ok(())
    } else {
        Err(Failure::InvalidPrompt)
    }
}
