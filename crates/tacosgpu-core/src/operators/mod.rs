//! Operators of the reference path that act on rows of values.
//!
//! 32-bit floats, one value at a time. Five of them work in place: each
//! overwrites its first row and needs no second buffer; the embedding lookup
//! writes into rows that the caller gives. Infinite and NaN values are
//! refused, on the way in and on the way out. The definitions,
//! operation for operation, are in docs/OPERATORS.md and docs/POSITIONS.md.
//!
//! What each file of this folder holds:
//!
//! - `embedding`: the rows of the embedding table that tokens name.
//! - `rms_norm`: each row divided by the root of its mean square, times a gain.
//! - `rotation`: queries and keys turned by the position of their token.
//! - `swiglu`: the gated activation of the feed-forward.
//! - `softmax`: scores turned into probabilities that add up to 1.
//! - `residual`: the addition of an update to a state.
//! - `hadamard`: a row turned by groups, with its signs, for the rotated tables of the
//!   hybrid models.
//! - `int8_groups`: a row rounded to 8 bits by groups, for the products of the hybrid models.
mod embedding;
mod hadamard;
mod int8_groups;
mod residual;
mod rms_norm;
mod rotation;
mod softmax;
mod swiglu;

pub use embedding::embedding_f32;
pub use hadamard::{fold_f32, unfold_f32, SignRow};
pub use int8_groups::{int8_groups, int8_round_f32};
pub use residual::add_f32;
pub use rms_norm::rms_norm_f32;
pub use rotation::rope_f32;
pub use softmax::softmax_f32;
pub use swiglu::swiglu_f32;

/// Whether no value is infinite or NaN.
pub(crate) fn all_finite(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}
