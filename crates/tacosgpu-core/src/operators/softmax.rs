//! Scores turned into probabilities that add up to 1.
use super::all_finite;
use crate::elementary::exp_f32;
use crate::Error;

/// Overwrite each score with its probability: `e^(score - max)`, divided by
/// the sum of these, which is kept in 64 bits.
///
/// No score, or an infinite or NaN score, is refused before anything is
/// written. Every result is between 0 and 1.
pub fn softmax_f32(scores: &mut [f32]) -> Result<(), Error> {
    if scores.is_empty() {
        return Err(Error::InvalidLength);
    }
    if !all_finite(scores) {
        return Err(Error::NonFiniteInput);
    }
    let mut max = scores[0];
    for &score in scores.iter() {
        if score > max {
            max = score;
        }
    }
    let mut sum = 0.0_f64;
    for score in scores.iter_mut() {
        *score = exp_f32(*score - max);
        sum += f64::from(*score);
    }
    // The largest score gives e^0 = 1: the sum is at least 1.
    let scale = (1.0 / sum) as f32;
    for score in scores.iter_mut() {
        *score *= scale;
    }
    Ok(())
}
