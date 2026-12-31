//! Single-threaded backend for one dedicated worker.
//! - context counts and takes the rows of the context chosen at creation.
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
pub mod prompt;
pub mod resident;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod worker;

#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
pub use context::Rows;
use tacosgpu_core::sha256;

pub const MODEL_BYTES: usize = 248_302_272;
pub const PROMPT_BYTES: usize = 65_536;
/// The context of a module created without one. Any other is given when the
/// module is created, from 1 to the length that the file declares.
pub const DEFAULT_CONTEXT: usize = 512;
/// The quota of new tokens of a request that gives none.
pub const DEFAULT_NEW_TOKENS: usize = 128;
/// Places lent to the reader of the directory of the file.
const PLACES: usize = 512;

const DIGEST: [u8; 32] = [
    0x3d, 0x7c, 0x6c, 0x90, 0xdd, 0x98, 0x71, 0x7a, 0x20, 0x3a, 0xdb, 0x22, 0xd5, 0xea, 0xcd, 0x25,
    0x81, 0x85, 0x0e, 0x40, 0xaa, 0x53, 0x27, 0xe1, 0x44, 0xb9, 0x77, 0x66, 0xca, 0xe5, 0xf7, 0xe3,
];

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
    if !(1..=PROMPT_BYTES).contains(&bytes) || limit == 0 {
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

/// The model is immutable after admission. A request borrows the rows of the
/// context of its module, and reads nothing that an earlier one left there.
pub struct Bonsai(Vec<u8>);

impl Bonsai {
    pub fn load(bytes: Vec<u8>) -> Result<Self, Failure> {
        if bytes.len() != MODEL_BYTES || sha256(&bytes) != DIGEST {
            return Err(Failure::InvalidModel);
        }
        Ok(Self(bytes))
    }
}
