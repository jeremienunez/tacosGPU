//! The rotation that gives a query or a key the position of its token.
use super::all_finite;
use crate::Error;

/// Rotate `values` in place by the table of one position, as
/// `RotaryPositions::write_table` writes it: a cosine and a sine for each pair.
///
/// The values are consecutive rows of `table.len()` values, one row per head.
/// In each row, value `j` and value `j + half` turn together:
/// `x0 cos - x1 sin` and `x0 sin + x1 cos`, as the scalar code of the
/// reference runtime does for this family of models.
///
/// Bad lengths, table or values are refused before anything is written. On
/// `NonFiniteOutput` the values may be partly overwritten: discard them.
pub fn rope_f32(values: &mut [f32], table: &[f32]) -> Result<(), Error> {
    if table.is_empty() || table.len() % 2 != 0 {
        return Err(Error::InvalidLength);
    }
    if values.is_empty() || values.len() % table.len() != 0 {
        return Err(Error::InvalidLength);
    }
    if !all_finite(table) {
        return Err(Error::InvalidScale);
    }
    if !all_finite(values) {
        return Err(Error::NonFiniteInput);
    }
    let half = table.len() / 2;
    for row in values.chunks_exact_mut(table.len()) {
        let (first, second) = row.split_at_mut(half);
        for ((a, b), turn) in first.iter_mut().zip(second).zip(table.chunks_exact(2)) {
            let (x0, x1, cosine, sine) = (*a, *b, turn[0], turn[1]);
            let (y0, y1) = (x0 * cosine - x1 * sine, x0 * sine + x1 * cosine);
            if !(y0.is_finite() && y1.is_finite()) {
                return Err(Error::NonFiniteOutput);
            }
            *a = y0;
            *b = y1;
        }
    }
    Ok(())
}
