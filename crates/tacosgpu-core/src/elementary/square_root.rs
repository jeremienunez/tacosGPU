//! The correctly rounded square root, on whole numbers.

/// The 32-bit float nearest to the square root of `x`.
/// A negative value gives NaN; zeros, infinity and NaN come back unchanged.
pub fn sqrt_f32(x: f32) -> f32 {
    let bits = x.to_bits();
    if x.is_nan() || x == 0.0 || bits == f32::INFINITY.to_bits() {
        return x;
    }
    if bits >> 31 != 0 {
        return f32::NAN;
    }
    // x = digits * 2^exponent, with 2^23 <= digits < 2^24.
    let mut digits = bits & 0x007f_ffff;
    let mut exponent = (bits >> 23) as i32 - 150;
    if bits >> 23 == 0 {
        // A subnormal float has no hidden leading digit: bring its first one to bit 23.
        let shift = digits.leading_zeros() - 8;
        digits <<= shift;
        exponent = -149 - shift as i32;
    } else {
        digits |= 0x0080_0000;
    }
    // Shift the digits by 25 or 26 bits, whichever leaves an even exponent:
    // x = scaled * 2^(2 * half), and scaled has 49 or 50 bits.
    let shift = if exponent & 1 == 0 { 26 } else { 25 };
    let half = (exponent - shift) / 2;
    let root = whole_root(u64::from(digits) << shift);
    // The root has 25 bits, and its last one rounds the 24 others. When that
    // bit is set the root is not exact: its square would be odd, and `scaled`
    // is even. The exact root is then over the halfway point, never on it.
    let rounded = (root + 1) >> 1;
    // The result is rounded * 2^(half + 1), with 2^23 <= rounded < 2^24.
    let exponent_field = (half + 151) as u32;
    f32::from_bits((exponent_field << 23) | (rounded as u32 & 0x007f_ffff))
}

/// The whole part of the square root of `value`, found one bit at a time.
/// `value` is at least 2^48 and under 2^50.
fn whole_root(value: u64) -> u64 {
    let mut root = 0_u64;
    let mut rest = value;
    let mut bit = 1_u64 << 48;
    while bit != 0 {
        if rest >= root + bit {
            rest -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}
