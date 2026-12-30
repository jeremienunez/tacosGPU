//! A row let through by its gates, and the activation of the convolution.
use crate::elementary::exp_f32;
use crate::operators::all_finite;
use crate::Error;

/// `1 / (1 + e^-x)`: between zero and one, both included.
pub(super) fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + exp_f32(-x))
}

/// `x / (1 + e^-x)`: zero far under zero, `x` itself far over it.
pub(super) fn silu(x: f32) -> f32 {
    x / (1.0 + exp_f32(-x))
}

/// Multiply each value by the share that its gate lets through,
/// `1 / (1 + e^-gate)`. A gate far under zero gives zero, a gate far over
/// zero gives the value itself.
///
/// Bad lengths or values are refused before anything is written. A share is
/// never over one, so the result is always finite.
pub fn gate_f32(values: &mut [f32], gates: &[f32]) -> Result<(), Error> {
    if values.is_empty() || values.len() != gates.len() {
        return Err(Error::InvalidLength);
    }
    if !(all_finite(values) && all_finite(gates)) {
        return Err(Error::NonFiniteInput);
    }
    for (value, &gate) in values.iter_mut().zip(gates) {
        *value *= sigmoid(gate);
    }
    Ok(())
}

/// Overwrite each value with `x / (1 + e^-x)`: what `swiglu_f32` gives for a
/// second row of ones.
///
/// An empty row or a bad value is refused before anything is written. The
/// result is never larger than the value, so it is always finite.
pub fn silu_f32(values: &mut [f32]) -> Result<(), Error> {
    if values.is_empty() {
        return Err(Error::InvalidLength);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    for value in values.iter_mut() {
        *value = silu(*value);
    }
    Ok(())
}
