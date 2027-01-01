//! The keys and values of a text, in the format that the caller chooses.
//!
//! What each file of this folder holds:
//!
//! - `block`: what the attention asks of the keys and values of one block.
//! - `exact`: the format of 32 bits, where a token is computed in its own place.
//! - `half`: one number in 16 bits, as every other format stores some.
mod block;
mod exact;
mod half;

pub(crate) use block::{KvBlock, KvSeen};
pub(crate) use exact::{ExactBlock, ExactRows};
pub use half::Half;
