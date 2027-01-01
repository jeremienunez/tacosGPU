//! The keys and values of a text, in the format that the caller chooses.
//!
//! What each file of this folder holds:
//!
//! - `half`: one number in 16 bits, as every format but the exact one stores some.
mod half;

pub use half::Half;
