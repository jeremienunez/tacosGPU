//! Elementary functions on 32-bit floats, written without the standard library.
//!
//! Rust has no square root and no exponential without `std`. These two use
//! only operations that IEEE 754 defines to the last bit, in a fixed order:
//! the same input word gives the same output word on every target. The
//! contract is in docs/OPERATORS.md.
//!
//! What each file of this folder holds:
//!
//! - `square_root`: the correctly rounded square root, on whole numbers.
//! - `exponential`: e to the x, from a sum of 14 terms in 64-bit floats.
mod exponential;
mod square_root;

pub use exponential::exp_f32;
pub use square_root::sqrt_f32;
