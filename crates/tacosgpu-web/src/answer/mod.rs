//! The answer to one request, whatever computes its tokens.
//! - book keeps what a model file says of itself from one request to the next.
//! - desk reads a request, checks it, has it computed and writes its text.
//! - generator is what computes the tokens: a card, or the session of the processor.
mod book;
mod desk;
mod generator;

pub use book::{Book, Family};
pub use desk::{Desk, Room};
#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
pub(crate) use generator::{Generator, Steps};
