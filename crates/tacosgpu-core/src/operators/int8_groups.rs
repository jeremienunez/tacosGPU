//! A row of activations rounded to 8 bits, group by group.
use super::all_finite;
use crate::Error;

/// The whole steps on each side of zero.
const LEVELS: f64 = 127.0;
/// Half a step: over it a level goes up, on it the even level is kept.
const HALF: f64 = 0.5;

/// Round `values` to whole steps, by consecutive groups of `group` values: the rule
/// `int8/<group>` of docs/HYBRID.md.
///
/// The scale of a group is its largest magnitude divided by 127, in 64 bits: it is never
/// infinite, and null for a null group only. Each value becomes its magnitude times 127,
/// divided by that largest magnitude, rounded to the nearest whole number, then given
/// its sign; half way between two whole numbers goes to the even one. The value is
/// then its step times the scale of its group. No inverse of the scale is taken, so a
/// group of very small values is rounded like another.
///
/// A group that does not divide the row (`InvalidShape`), lent rows of another length
/// (`InvalidLength`) and an infinite or NaN value (`NonFiniteInput`) are refused before
/// anything is written.
pub fn int8_groups(
    values: &[f32],
    group: usize,
    steps: &mut [i8],
    scales: &mut [f64],
) -> Result<(), Error> {
    if group == 0 || values.is_empty() || values.len() % group != 0 {
        return Err(Error::InvalidShape);
    }
    if steps.len() != values.len() || scales.len() != values.len() / group {
        return Err(Error::InvalidLength);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    let groups = values.chunks_exact(group).zip(steps.chunks_exact_mut(group));
    for ((part, found), scale) in groups.zip(scales.iter_mut()) {
        let mut peak = 0.0_f64;
        for &value in part {
            if magnitude(value) > peak {
                peak = magnitude(value);
            }
        }
        *scale = peak / LEVELS;
        for (step, &value) in found.iter_mut().zip(part) {
            let level = if peak > 0.0 { magnitude(value) * LEVELS / peak } else { 0.0 };
            // A level is between 0 and 127: its whole part is itself a step.
            let whole = level as i8;
            let rest = level - f64::from(whole);
            let rounded = whole + i8::from(rest > HALF || (rest == HALF && whole % 2 != 0));
            *step = if value.is_sign_negative() { -rounded } else { rounded };
        }
    }
    Ok(())
}

fn magnitude(value: f32) -> f64 {
    f64::from(f32::from_bits(value.to_bits() & (u32::MAX >> 1)))
}
