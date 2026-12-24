//! The sine and the cosine, from sums of 10 and 11 terms in 64-bit floats.
use super::quarter_turns::quarter_turns;

/// The sine stops at r^19 / 19! and the cosine at r^20 / 20!: with |r| under
/// 0.786, what follows is under 1e-19.
const SINE_TERMS: u32 = 9;
const COSINE_TERMS: u32 = 10;

/// sin r for r between -pi/4 and pi/4: r (1 - r^2 / 6 (1 - r^2 / 20 (...))).
fn sine_of_part(r: f64) -> f64 {
    let z = r * r;
    let mut sum = 1.0_f64;
    for n in (1..=SINE_TERMS).rev() {
        sum = 1.0 - z * sum / f64::from(2 * n * (2 * n + 1));
    }
    r * sum
}

/// cos r for r between -pi/4 and pi/4: 1 - r^2 / 2 (1 - r^2 / 12 (...)).
fn cosine_of_part(r: f64) -> f64 {
    let z = r * r;
    let mut sum = 1.0_f64;
    for n in (1..=COSINE_TERMS).rev() {
        sum = 1.0 - z * sum / f64::from((2 * n - 1) * 2 * n);
    }
    sum
}

/// The sine and the cosine of `x`, each one of the two 32-bit floats around
/// the exact value. Infinity and NaN give NaN.
pub(crate) fn sin_cos_f32(x: f32) -> (f32, f32) {
    if !x.is_finite() {
        return (f32::NAN, f32::NAN);
    }
    let size = f32::from_bits(x.to_bits() & 0x7fff_ffff);
    // Under 0.5 there is no quarter turn to take away.
    if size < 0.5 {
        let r = f64::from(x);
        return (sine_of_part(r) as f32, cosine_of_part(r) as f32);
    }
    let (q, r) = quarter_turns(size);
    let (s, c) = (sine_of_part(r), cosine_of_part(r));
    let (sine, cosine) = match q {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    };
    ((if x < 0.0 { -sine } else { sine }) as f32, cosine as f32)
}

/// One of the two 32-bit floats around sin x; a zero comes back as it is.
pub fn sin_f32(x: f32) -> f32 {
    sin_cos_f32(x).0
}

/// One of the two 32-bit floats around cos x; exactly 1 for a zero.
pub fn cos_f32(x: f32) -> f32 {
    sin_cos_f32(x).1
}
