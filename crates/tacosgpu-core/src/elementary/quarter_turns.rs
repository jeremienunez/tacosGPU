//! How many quarter turns an angle holds and what is left, on whole numbers.
//!
//! A 32-bit float can be as large as 3.4e38. Subtracting a rounded multiple of
//! pi / 2 from it would leave nothing right. Here the angle is multiplied by
//! 2 / pi as a whole number of 128 digits: the quarter turns are whole, and
//! what is left of the product is known to 100 binary digits.
use core::f64::consts::FRAC_PI_2;

/// The first 256 binary digits of 2 / pi after the point, most significant
/// word first.
const TWO_OVER_PI: [u64; 4] =
    [0xa2f9_836e_4e44_1529, 0xfc27_57d1_f534_ddc0, 0xdb62_9599_3c43_9041, 0xfe51_63ab_debb_c561];
/// 2^-126. Word: 3810000000000000.
const LAST_DIGIT: f64 = 1.175_494_350_822_287_5e-38;

/// The 64-bit word of 2 / pi number `index` from the last; zero past the first.
fn limb(index: usize) -> u64 {
    if index < 4 {
        TWO_OVER_PI[3 - index]
    } else {
        0
    }
}

/// A finite `x` of 0.5 or more is `q` quarter turns plus `r`, with `r` between
/// -pi/4 and pi/4. Returns `q` modulo 4 and `r`.
pub(super) fn quarter_turns(x: f32) -> (u32, f64) {
    // x = m 2^e, with m a whole number of 24 digits and e from -24 to 104.
    let bits = x.to_bits();
    let m = u128::from((bits & 0x007f_ffff) | 0x0080_0000);
    let e = (bits >> 23) as i32 - 150;
    // The 128 digits of 2 / pi that decide x * 2 / pi modulo 4: from the one
    // that weighs 2 once multiplied by 2^e, down to the one that weighs 2^-126.
    let shift = (130 - e) as usize;
    let (q, t) = (shift / 64, shift % 64);
    let mut window = (u128::from(limb(q + 1)) << 64) | u128::from(limb(q));
    if t != 0 {
        window = (window >> t) | (u128::from(limb(q + 2)) << (128 - t));
    }
    // x * 2 / pi modulo 4, with 126 digits after the point; half a quarter
    // turn is added so that the two upper digits are the nearest whole number.
    let turns = window.wrapping_mul(m).wrapping_add(1 << 125);
    let left = (turns & ((1 << 126) - 1)) as i128 - (1 << 125);
    ((turns >> 126) as u32, left as f64 * LAST_DIGIT * FRAC_PI_2)
}
