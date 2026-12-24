//! Operators of the reference path that act on one row of values.
//!
//! 32-bit floats, one value at a time, in place: each operator overwrites its
//! first row and needs no second buffer. Infinite and NaN values are refused,
//! on the way in and on the way out. The definitions, operation for operation,
//! are in docs/OPERATORS.md.
//!
//! What each file of this folder holds:
//!
//! - `rms_norm`: each row divided by the root of its mean square, times a gain.
//! - `swiglu`: the gated activation of the feed-forward.
//! - `softmax`: scores turned into probabilities that add up to 1.
//! - `residual`: the addition of an update to a state.
mod residual;
mod rms_norm;
mod softmax;
mod swiglu;

pub use residual::add_f32;
pub use rms_norm::rms_norm_f32;
pub use softmax::softmax_f32;
pub use swiglu::swiglu_f32;

/// Whether no value is infinite or NaN.
fn all_finite(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}
