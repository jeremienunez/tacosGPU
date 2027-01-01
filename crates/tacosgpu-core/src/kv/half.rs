//! One number in 16 bits, rounded in whole numbers so that a graphics card can do the same.

const SIGN: u32 = 0x8000;
/// How much higher a 32-bit float holds its sign.
const HIGHER: u32 = 16;
/// The low bits of a 32-bit float that 16 bits do not keep.
const DROPPED: u32 = 13;
const HALFWAY_LESS_ONE: u32 = 0x0fff;
/// What the exponent of a 32-bit float counts more, at the place of a 16-bit one.
const REBIAS: u32 = (127 - 15) << 10;
const SMALLEST: u32 = 0x0400;
const LARGEST: u32 = 0x7bff;
/// The smallest 32-bit magnitude that rounds to a normal number: 2^-14 - 2^-25.
const FIRST_KEPT: u32 = 0x387f_e000;

/// A binary16 number that every graphics card reads alike: normal, or zero without a sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Half(u16);

impl Half {
    /// The nearest number, ties to even. One too small for a normal number becomes zero, one
    /// too large the largest finite number. An infinite or NaN `value` becomes that number too:
    /// refuse it before.
    pub fn of(value: f32) -> Self {
        let word = value.to_bits();
        let magnitude = word & !(SIGN << HIGHER);
        if magnitude < FIRST_KEPT {
            return Self(0);
        }
        let odd = magnitude >> DROPPED & 1;
        let near = ((magnitude + HALFWAY_LESS_ONE + odd) >> DROPPED).saturating_sub(REBIAS);
        Self((word >> HIGHER & SIGN | near.clamp(SMALLEST, LARGEST)) as u16)
    }

    /// The number that the low bits of a word store.
    pub(super) const fn stored(word: u32) -> Self {
        Self(word as u16)
    }

    /// What is stored.
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// The same number in 32 bits.
    pub fn value(self) -> f32 {
        let (bits, magnitude) = (self.0 as u32, self.0 as u32 & !SIGN);
        if magnitude == 0 {
            return 0.0;
        }
        f32::from_bits((bits & SIGN) << HIGHER | (magnitude + REBIAS) << DROPPED)
    }
}
