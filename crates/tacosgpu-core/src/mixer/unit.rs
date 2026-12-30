//! Rows brought to length one, for the queries and the keys of the recurrence.
use crate::elementary::sqrt_wide;
use crate::operators::all_finite;
use crate::Error;

/// Divide each row of `row` values by its length, the root of the sum of its
/// squares, or by `floor` when the row is shorter than it.
///
/// The squares are summed in 64 bits, so no finite row overflows, and each
/// value is divided in 64 bits and rounded once. A null row stays null: with
/// a floor of zero it is left as it is, never divided by nothing.
///
/// Bad lengths, floor or values are refused before anything is written. A
/// result is never larger than one.
pub fn unit_f32(values: &mut [f32], row: usize, floor: f32) -> Result<(), Error> {
    if row == 0 || values.is_empty() || values.len() % row != 0 {
        return Err(Error::InvalidLength);
    }
    if !(floor.is_finite() && floor >= 0.0) {
        return Err(Error::InvalidEpsilon);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    for row in values.chunks_exact_mut(row) {
        let squares: f64 = row.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
        let length = sqrt_wide(squares).max(f64::from(floor));
        if length > 0.0 {
            for x in row.iter_mut() {
                *x = (f64::from(*x) / length) as f32;
            }
        }
    }
    Ok(())
}
