//! The causal convolution of a recurrent block, token by token, with its memory.
use super::gate::silu;
use super::Floats;
use crate::operators::all_finite;
use crate::Error;

/// Pass the row of one token through the convolution, and remember the row.
///
/// `row` has one value per channel. `taps` has as many taps per channel as
/// the convolution is wide, one channel after the other, the tap of the
/// oldest row first. `past` holds the rows of the tokens before this one, one
/// fewer than the taps, the oldest first; a text starts with a memory of zeros.
///
/// Each value of `row` becomes the sum of its taps times what its channel
/// held for the last tokens, this one included, then `sum / (1 + e^-sum)`.
/// The memory then drops its oldest row and takes the row as it came in.
///
/// Bad lengths or values are refused before anything is written, and
/// so is a sum that leaves the range of a 32-bit float: the sums are all
/// computed once before the first one is kept.
pub fn causal_conv_f32(taps: Floats<'_>, past: &mut [f32], row: &mut [f32]) -> Result<(), Error> {
    let channels = row.len();
    if channels == 0 || taps.is_empty() || taps.len() % channels != 0 {
        return Err(Error::InvalidLength);
    }
    let before = taps.len() / channels - 1;
    if before.checked_mul(channels) != Some(past.len()) {
        return Err(Error::InvalidLength);
    }
    if !(all_finite(past) && all_finite(row)) {
        return Err(Error::NonFiniteInput);
    }
    for keep in [false, true] {
        for (channel, own) in taps.rows(before + 1).enumerate() {
            let mut sum = 0.0_f64;
            for (back, tap) in own.iter().enumerate() {
                let held =
                    if back < before { past[channels * back + channel] } else { row[channel] };
                sum += f64::from(tap) * f64::from(held);
            }
            let sum = sum as f32;
            if !sum.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            if keep {
                // The oldest value of the channel is no longer read: the
                // value that came in takes its place until the rows turn.
                if before > 0 {
                    past[channel] = row[channel];
                }
                row[channel] = silu(sum);
            }
        }
    }
    if before > 0 {
        past.rotate_left(channels);
    }
    Ok(())
}
