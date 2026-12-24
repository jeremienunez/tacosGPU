//! Each row divided by the root of its mean square, times a gain.
use super::all_finite;
use crate::elementary::sqrt_f32;
use crate::Error;

/// Normalize `values` in place. They are consecutive rows of `gain.len()`
/// values: one row for a block, one row per head for queries and keys.
///
/// Each row is divided by the square root of its mean square plus `epsilon`,
/// then multiplied by the gain, as the scalar code of the reference runtime
/// does: 32-bit squares in a 64-bit sum, the rest in 32 bits.
///
/// Bad lengths, epsilon, gain or values are refused before anything is
/// written. On `NonFiniteOutput` the values may be partly overwritten:
/// discard them.
pub fn rms_norm_f32(values: &mut [f32], gain: &[f32], epsilon: f32) -> Result<(), Error> {
    if gain.is_empty() || values.is_empty() || values.len() % gain.len() != 0 {
        return Err(Error::InvalidLength);
    }
    if !(epsilon.is_finite() && epsilon >= 0.0) {
        return Err(Error::InvalidEpsilon);
    }
    if !all_finite(gain) {
        return Err(Error::InvalidScale);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    for row in values.chunks_exact_mut(gain.len()) {
        let mut sum = 0.0_f64;
        for &x in row.iter() {
            sum += f64::from(x * x);
        }
        let mean = (sum / row.len() as f64) as f32;
        let level = mean + epsilon;
        // A level of zero would divide by zero, and an infinite one would
        // turn the row into zeros.
        if !(level > 0.0 && level.is_finite()) {
            return Err(Error::NonFiniteOutput);
        }
        let scale = 1.0 / sqrt_f32(level);
        for (x, &g) in row.iter_mut().zip(gain) {
            let y = *x * scale * g;
            if !y.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *x = y;
        }
    }
    Ok(())
}
