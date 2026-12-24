//! The gated activation of the feed-forward.
use super::all_finite;
use crate::elementary::exp_f32;
use crate::Error;

/// Overwrite each value of `gate` with `gate / (1 + e^-gate) * up`.
///
/// Bad lengths or values are refused before anything is written. On
/// `NonFiniteOutput` the gate may be partly overwritten: discard it.
pub fn swiglu_f32(gate: &mut [f32], up: &[f32]) -> Result<(), Error> {
    if gate.is_empty() || gate.len() != up.len() {
        return Err(Error::InvalidLength);
    }
    if !(all_finite(gate) && all_finite(up)) {
        return Err(Error::NonFiniteInput);
    }
    for (g, &u) in gate.iter_mut().zip(up) {
        let y = *g / (1.0 + exp_f32(-*g)) * u;
        if !y.is_finite() {
            return Err(Error::NonFiniteOutput);
        }
        *g = y;
    }
    Ok(())
}
