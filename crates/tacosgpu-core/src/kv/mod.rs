//! The keys and values of a text, in the format that the caller chooses.
//!
//! What each file of this folder holds:
//!
//! - `block`: what the attention asks of the keys and values of one block.
//! - `closed`: the pages of a text, read without decoding a row.
//! - `exact`: the format of 32 bits, where a token is computed in its own place.
//! - `hadamard_mix`: a mix that no file gives, signs and the matrix of Walsh-Hadamard.
//! - `half`: one number in 16 bits, as every other format stores some.
//! - `layout`: how much a text takes in a format.
//! - `levels`: the sizes that a code of 4 or of 2 bits can name.
//! - `mix`: the change of axes of a head before its numbers are coded.
//! - `mixes`: where the mix of each head comes from.
//! - `packed`: the format of 16 bits, two numbers in a word.
//! - `page`: 128 rows of a head in a code of 4 or of 2 bits.
//! - `paged`: pages that fill in 16 bits, then close in 4 or in 2.
//! - `room`: the rows that the caller lends for every format but the exact one.
//! - `words`: numbers of a few bits in words of 32.
mod block;
mod closed;
mod exact;
mod hadamard_mix;
mod half;
mod layout;
mod levels;
mod mix;
mod mixes;
mod packed;
mod page;
mod paged;
mod room;
mod words;

pub(crate) use block::{KvBlock, KvSeen};
pub use closed::ClosedPages;
pub(crate) use exact::{ExactBlock, ExactRows};
pub use hadamard_mix::HadamardMix;
pub use half::Half;
pub use layout::KvLayout;
pub use levels::KvLevels;
pub use mix::{KvMix, MatrixMix};
pub use page::KvPage;
pub(crate) use paged::side_bytes;
pub use room::KvRoom;
