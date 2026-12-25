//! Grouped-query attention: what one token takes from the tokens that it sees.
//!
//! 32-bit floats, one value at a time. Several heads of queries share one
//! head of keys and values. Nothing is allocated: the caller owns every row.
//! Infinite and NaN values are refused, on the way in and on the way out.
//! The definitions, operation for operation, are in docs/ATTENTION.md.
//!
//! What each file of this folder holds:
//!
//! - `heads`: what a model fixes: its heads, which ones share, the scale.
//! - `shares`: how much of each visible token one head of queries takes.
//! - `mix`: the values of the visible tokens, mixed by those shares.
mod heads;
mod mix;
mod shares;

pub use heads::GroupedAttention;
