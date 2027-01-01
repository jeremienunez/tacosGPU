//! The model file, while it arrives.
//!
//! - `admitted` lists the files that the module takes: their lengths and their SHA-256.
//! - `digest` counts the SHA-256 of bytes that come in pieces.
//! - `arrival` reads the file in order, and says whether the whole of it came as it was published.
mod admitted;
mod arrival;
mod digest;

pub use admitted::{Admitted, DENSE};
pub use arrival::{Arrival, File, PIECE};
pub use digest::Digest;
