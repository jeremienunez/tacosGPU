//! Single-threaded backend for one dedicated worker.
//! - refusal says why a model is not opened, or why a request has no answer.
//! - file reads the model file piece by piece, and says whether the whole of it is the right one.
//! - settings reads what the page sets for a model, and says what holds for its file.
//! - served is what a module does for its page, whatever computes.
//! - answer has one request answered, whatever computes its tokens.
//! - processor serves the 1.7B file on the processor.
//! - card takes a model to a graphics card, whatever drives it.
//! - model holds the 1.7B file, and reads its directory, its vocabulary and its length.
//! - prompt reads a text or a conversation and writes its tokens.
//! - account writes for the page why a request has no answer.
//! - resident plans device buffers for the optional WebGPU variant.
//! - device lends the model and accepts batches of GPU-selected IDs.
//! - worker owns the memory exposed only to the companion JavaScript module.
#![deny(unsafe_code)]

pub mod account;
pub mod answer;
pub mod card;
#[cfg(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown"))]
mod device;
pub mod file;
mod model;
#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
pub mod processor;
pub mod prompt;
mod refusal;
pub mod resident;
pub mod served;
pub mod settings;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod worker;

pub use model::Bonsai;
#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
pub use processor::Rows;
pub use refusal::{Failure, Refusal};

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
