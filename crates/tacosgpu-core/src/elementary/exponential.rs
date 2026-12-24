//! e to the x, from a sum of 14 terms in 64-bit floats.
use core::f64::consts::LOG2_E;

/// The upper digits of ln 2. Its last 21 bits are zero, so that its product
/// with a small whole number is exact. Word: 3fe62e42fee00000.
const LN2_HIGH: f64 = 0.693_147_180_369_123_8;
/// What `LN2_HIGH` leaves out of ln 2. Word: 3dea39ef35793c76.
const LN2_LOW: f64 = 1.908_214_929_270_587_7e-10;
/// The sum stops at r^13 / 13!: with |r| under 0.35, what follows is under 1e-17.
const TERMS: u32 = 13;

/// One of the two 32-bit floats around e^x.
/// Over 89 the result is infinity, under -104 it is zero; NaN gives NaN.
pub fn exp_f32(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x > 89.0 {
        return f32::INFINITY;
    }
    if x < -104.0 {
        return 0.0;
    }
    // x = k ln 2 + r, with k whole and |r| under 0.35.
    let x = f64::from(x);
    let scaled = x * LOG2_E;
    let k = (scaled + if scaled >= 0.0 { 0.5 } else { -0.5 }) as i32;
    let whole = f64::from(k);
    let r = (x - whole * LN2_HIGH) - whole * LN2_LOW;
    // 1 + r + r^2 / 2 + ... + r^13 / 13!, from the last term to the first.
    let mut sum = 1.0_f64;
    for n in (1..=TERMS).rev() {
        sum = 1.0 + r * sum / f64::from(n);
    }
    // e^x = sum * 2^k. k is between -150 and 128: 2^k is a 64-bit float, the
    // product is exact, and the only rounding is the one to 32 bits.
    let power = f64::from_bits(((k + 1023) as u64) << 52);
    (sum * power) as f32
}
