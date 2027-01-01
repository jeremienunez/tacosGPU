//! The model file, while it arrives.
//!
//! - `admitted` lists the files that the module takes: their lengths and their SHA-256.
//! - `digest` counts the SHA-256 of bytes that come in pieces.
//! - `arrival` reads the file in order, and says whether the whole of it came as it was published.
//! - `directory` reads what the start of the file says of the whole.
mod admitted;
mod arrival;
mod digest;
mod directory;

pub use admitted::{Admitted, DENSE, HYBRID};
pub use arrival::{Arrival, File, PIECE};
pub use digest::Digest;
pub use directory::{Directory, Start};
