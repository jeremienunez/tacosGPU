//! A prompt read in batches beside the same prompt read one token at a time, on the whole small
//! hybrids. What is shown to have the same bits has them on the card that ran the proof, and says
//! nothing of another one.
//!
//! - `setup` gives the choices, the batches and the texts of these proofs.
//! - `kept` reads what a card keeps of a text, and says where two readings part.
//! - `same_bits` holds a reading in batches to a reading of one token at a time.
//! - `both_ends` marks the words that a reading must leave alone, and finds them again.
//! - `no_later` reads two texts that differ only at their end: what their common tokens leave.
mod both_ends;
mod kept;
mod no_later;
mod same_bits;
mod setup;

pub use both_ends::untouched;
pub use no_later::without_later;
pub use same_bits::as_one_by_one;
