//! The write weight and the decay of each head of the recurrence.
use super::gate::sigmoid;
use super::Floats;
use crate::elementary::{exp_wide, ln_wide};
use crate::operators::all_finite;
use crate::Error;

/// Past this, the reference runtime takes `ln(1 + e^x)` to be `x` itself.
const LINEAR: f64 = 20.0;
/// Under this, `1 + e^x` is one in 64 bits.
const SILENT: f64 = -64.0;
/// Under this, `e^x` is zero for a 32-bit float.
const LOWEST: f64 = -128.0;

/// `ln(1 + e^x)`, never negative.
fn softplus(x: f64) -> f64 {
    if x > LINEAR {
        x
    } else if x < SILENT {
        0.0
    } else {
        ln_wide(1.0 + exp_wide(x))
    }
}

/// Turn the two gates of each head into its write weight and its decay.
///
/// On the way in, `write` and `forget` hold one gate per head. On the way
/// out, `write` holds `1 / (1 + e^-gate)`, and `forget` holds
/// `e^(rate * ln(1 + e^(gate + bias)))`, computed in 64 bits and rounded once.
/// A rate is never over zero, so both stay between zero and one, both included.
///
/// Bad lengths, a rate that is over zero and bad gates are refused before
/// anything is written.
pub fn recurrence_rates_f32(
    write: &mut [f32],
    forget: &mut [f32],
    bias: Floats<'_>,
    rate: Floats<'_>,
) -> Result<(), Error> {
    let heads = write.len();
    if heads == 0 || [forget.len(), bias.len(), rate.len()] != [heads; 3] {
        return Err(Error::InvalidLength);
    }
    if rate.iter().any(|rate| rate > 0.0) {
        return Err(Error::InvalidScale);
    }
    if !(all_finite(write) && all_finite(forget)) {
        return Err(Error::NonFiniteInput);
    }
    for value in write.iter_mut() {
        *value = sigmoid(*value);
    }
    for (value, (bias, rate)) in forget.iter_mut().zip(bias.iter().zip(rate.iter())) {
        let fall = f64::from(rate) * softplus(f64::from(*value) + f64::from(bias));
        *value = if fall < LOWEST { 0.0 } else { exp_wide(fall) as f32 };
    }
    Ok(())
}
