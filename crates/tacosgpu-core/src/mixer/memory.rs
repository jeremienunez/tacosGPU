//! One token through the memory of one head of the recurrence.
use crate::elementary::sqrt_wide;
use crate::operators::all_finite;
use crate::Error;

/// Update the memory of one head with a token, and read it.
///
/// `cells` holds one value per pair of a key place and a value place, the
/// places of a key one after the other. With `n` values per head:
///
/// 1. every cell is multiplied by `forget`;
/// 2. for each value place, what the memory holds for `key` is the sum of its
///    cells times the key, and the gap to `value` is multiplied by `write`;
/// 3. each cell takes its share of that gap, by its place in the key;
/// 4. `read` is, for each value place, the sum of the new cells times
///    `query`, divided by the root of `n`.
///
/// `query` and `key` are expected at length one, as `unit_f32` leaves them;
/// `forget` and `write` are shares, as `recurrence_rates_f32` gives them.
/// Sums are carried in 64 bits; each cell and each read is rounded once.
///
/// Bad lengths, a share outside zero to one, and bad values are refused
/// before anything is written, and so is a cell or a read that leaves the
/// range of a 32-bit float: all are computed once before the first is kept.
pub fn recurrence_f32(
    cells: &mut [f32],
    query: &[f32],
    key: &[f32],
    value: &[f32],
    forget: f32,
    write: f32,
    read: &mut [f32],
) -> Result<(), Error> {
    let size = query.len();
    if size == 0 || [key.len(), value.len(), read.len()] != [size; 3] {
        return Err(Error::InvalidLength);
    }
    if size.checked_mul(size) != Some(cells.len()) {
        return Err(Error::InvalidLength);
    }
    let share = |rate: f32| (0.0..=1.0).contains(&rate);
    if !(share(forget) && share(write)) {
        return Err(Error::InvalidScale);
    }
    if !(all_finite(cells) && all_finite(query) && all_finite(key) && all_finite(value)) {
        return Err(Error::NonFiniteInput);
    }
    let (forget, write) = (f64::from(forget), f64::from(write));
    let depth = sqrt_wide(size as f64);
    for keep in [false, true] {
        for place in 0..size {
            let mut found = 0.0_f64;
            for at in 0..size {
                found += forget * f64::from(cells[size * at + place]) * f64::from(key[at]);
            }
            let gap = write * (f64::from(value[place]) - found);
            let mut seen = 0.0_f64;
            for at in 0..size {
                let kept = forget * f64::from(cells[size * at + place]);
                let cell = (kept + f64::from(key[at]) * gap) as f32;
                if !cell.is_finite() {
                    return Err(Error::NonFiniteOutput);
                }
                seen += f64::from(cell) * f64::from(query[at]);
                if keep {
                    cells[size * at + place] = cell;
                }
            }
            let seen = (seen / depth) as f32;
            if !seen.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            if keep {
                read[place] = seen;
            }
        }
    }
    Ok(())
}
