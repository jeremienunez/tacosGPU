//! The natural logarithm, from a sum of 13 terms in 64-bit floats.
use super::exponential::{LN2_HIGH, LN2_LOW};
use core::f64::consts::SQRT_2;

/// The sum stops at s^25 / 25: with |s| under 0.172, what follows is under 1e-21.
const TERMS: u32 = 12;

/// One of the two 32-bit floats around ln x; exactly zero for 1.
/// Zero gives minus infinity and a negative value NaN; infinity and NaN come back.
pub fn ln_f32(x: f32) -> f32 {
    if x.is_nan() || x == f32::INFINITY {
        return x;
    }
    if x == 0.0 {
        return f32::NEG_INFINITY;
    }
    if x < 0.0 {
        return f32::NAN;
    }
    ln_wide(f64::from(x)) as f32
}

/// ln x as a 64-bit float, for a positive x that came from a 32-bit float.
pub(crate) fn ln_wide(x: f64) -> f64 {
    // x = 2^e m, with m between the root of 1/2 and the root of 2.
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i32 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    // ln m = 2 (s + s^3 / 3 + ... + s^25 / 25), with s = (m - 1) / (m + 1),
    // from the last term to the first.
    let s = (m - 1.0) / (m + 1.0);
    let z = s * s;
    let mut sum = 0.0_f64;
    for n in (0..=TERMS).rev() {
        sum = 1.0 / f64::from(2 * n + 1) + z * sum;
    }
    // ln x = e ln 2 + ln m. The product with the upper digits of ln 2 is exact.
    let whole = f64::from(e);
    whole * LN2_HIGH + (2.0 * s * sum + whole * LN2_LOW)
}
