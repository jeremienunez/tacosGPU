//! The keys and values of a text, in the format that the caller chooses.
//!
//! What each file of this folder holds:
//!
//! - `block`: what the attention asks of the keys and values of one block.
//! - `exact`: the format of 32 bits, where a token is computed in its own place.
//! - `half`: one number in 16 bits, as every other format stores some.
//! - `packed`: the format of 16 bits, two numbers in a word.
//! - `layout`: how much a text takes in a format.
//! - `levels`: the sizes that a code of 4 or of 2 bits can name.
//! - `room`: the rows that the caller lends for every format but the exact one.
//! - `words`: numbers of a few bits in words of 32.
mod block;
mod exact;
mod half;
mod layout;
mod levels;
mod packed;
mod room;
mod words;

pub(crate) use block::{KvBlock, KvSeen};
pub(crate) use exact::{ExactBlock, ExactRows};
pub use half::Half;
pub use layout::KvLayout;
pub use levels::KvLevels;
pub use room::KvRoom;
