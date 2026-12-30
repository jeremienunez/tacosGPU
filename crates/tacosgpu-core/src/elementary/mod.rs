//! Elementary functions on 32-bit floats, written without the standard library.
//!
//! Rust has no square root, exponential, logarithm, sine or cosine without
//! `std`. These use only operations that IEEE 754 defines to the last bit and
//! whole numbers, in a fixed order: the same input word gives the same output
//! word on every target. The contracts are in docs/OPERATORS.md and
//! docs/POSITIONS.md.
//!
//! What each file of this folder holds:
//!
//! - `square_root`: the correctly rounded square root, on whole numbers, and a
//!   64-bit root for sums of squares.
//! - `exponential`: e to the x, from a sum of 14 terms in 64-bit floats.
//! - `logarithm`: ln x, from a sum of 13 terms in 64-bit floats.
//! - `quarter_turns`: an angle as whole quarter turns and what is left.
//! - `sine_cosine`: sin x and cos x, from sums of 10 and 11 terms.
mod exponential;
mod logarithm;
mod quarter_turns;
mod sine_cosine;
mod square_root;

pub use exponential::exp_f32;
pub(crate) use exponential::exp_wide;
pub use logarithm::ln_f32;
pub(crate) use logarithm::ln_wide;
pub(crate) use sine_cosine::sin_cos_f32;
pub use sine_cosine::{cos_f32, sin_f32};
pub use square_root::sqrt_f32;
pub(crate) use square_root::sqrt_wide;
