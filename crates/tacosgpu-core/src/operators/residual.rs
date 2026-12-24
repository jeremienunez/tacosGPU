//! The addition of an update to a state.
use super::all_finite;
use crate::Error;

/// Overwrite each value of `state` with `state + update`.
///
/// Bad lengths or values are refused before anything is written. On
/// `NonFiniteOutput` the state may be partly overwritten: discard it.
pub fn add_f32(state: &mut [f32], update: &[f32]) -> Result<(), Error> {
    if state.is_empty() || state.len() != update.len() {
        return Err(Error::InvalidLength);
    }
    if !(all_finite(state) && all_finite(update)) {
        return Err(Error::NonFiniteInput);
    }
    for (s, &u) in state.iter_mut().zip(update) {
        let y = *s + u;
        if !y.is_finite() {
            return Err(Error::NonFiniteOutput);
        }
        *s = y;
    }
    Ok(())
}
