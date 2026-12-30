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
        let peak = peak_of(part);
        *scale = peak / LEVELS;
        for (step, &value) in found.iter_mut().zip(part) {
            *step = step_of(value, peak);
        }
    }
    Ok(())
}

/// Round `values` in place by consecutive groups of `group` values: each becomes the
/// value that its step stands for, the step that `int8_groups` gives it times the scale
/// of its group, rounded once to 32 bits. It is what a table receives under the rule
/// `int8/<group>`, as a row of 32-bit floats.
///
/// A group that does not divide the row (`InvalidShape`) and an infinite or NaN value
/// (`NonFiniteInput`) are refused before anything is written. No result is larger than
/// the largest value of its group.
pub fn int8_round_f32(values: &mut [f32], group: usize) -> Result<(), Error> {
    if group == 0 || values.is_empty() || values.len() % group != 0 {
        return Err(Error::InvalidShape);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    for part in values.chunks_exact_mut(group) {
        let peak = peak_of(part);
        let scale = peak / LEVELS;
        for value in part.iter_mut() {
            *value = (f64::from(step_of(*value, peak)) * scale) as f32;
        }
    }
    Ok(())
}

/// The largest magnitude of a group.
fn peak_of(part: &[f32]) -> f64 {
    let mut peak = 0.0_f64;
    for &value in part {
        if magnitude(value) > peak {
            peak = magnitude(value);
        }
    }
    peak
}

/// The step of a value in a group of largest magnitude `peak`.
fn step_of(value: f32, peak: f64) -> i8 {
    let level = if peak > 0.0 { magnitude(value) * LEVELS / peak } else { 0.0 };
    // A level is between 0 and 127: its whole part is itself a step.
    let whole = level as i8;
    let rest = level - f64::from(whole);
    let rounded = whole + i8::from(rest > HALF || (rest == HALF && whole % 2 != 0));
    if value.is_sign_negative() {
        -rounded
    } else {
        rounded
    }
}

fn magnitude(value: f32) -> f64 {
    f64::from(f32::from_bits(value.to_bits() & (u32::MAX >> 1)))
}
