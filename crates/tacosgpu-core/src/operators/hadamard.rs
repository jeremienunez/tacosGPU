//! A row turned by the normalized Walsh-Hadamard matrix, group by group, with its signs.
use super::all_finite;
use crate::elementary::sqrt_f32;
use crate::Error;

/// The bytes of a stored sign: a 32-bit whole number, low byte first.
const SIGN_BYTES: usize = 4;
const PLUS: [u8; SIGN_BYTES] = 1_i32.to_le_bytes();
const MINUS: [u8; SIGN_BYTES] = (-1_i32).to_le_bytes();

/// One sign per value, left in place in the model file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignRow<'a> {
    bytes: &'a [u8],
}

impl<'a> SignRow<'a> {
    /// Check every sign once: `InvalidCode` for a number that is neither +1 nor -1,
    /// `InvalidLength` for bytes that are not whole numbers.
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() % SIGN_BYTES != 0 {
            return Err(Error::InvalidLength);
        }
        match bytes.chunks_exact(SIGN_BYTES).all(|sign| sign == PLUS || sign == MINUS) {
            true => Ok(Self { bytes }),
            false => Err(Error::InvalidCode),
        }
    }

    pub const fn len(&self) -> usize {
        self.bytes.len() / SIGN_BYTES
    }

    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Multiply each value by its sign.
    fn apply(&self, values: &mut [f32]) {
        for (value, sign) in values.iter_mut().zip(self.bytes.chunks_exact(SIGN_BYTES)) {
            if sign == MINUS {
                *value = -*value;
            }
        }
    }
}

/// What a product by a rotated table receives: the signs, then the matrix, in place.
///
/// The row is consecutive groups of `block` values, a power of two. Entry (r, c) of the
/// matrix of a group is (-1)^popcount(r & c) / sqrt(block): the row is turned by sums and
/// differences in 32 bits, then scaled once. `signs` is `None` for a file without signs.
///
/// A group that is not a power of two (`InvalidShape`), a row that is not whole groups,
/// a missing sign (`InvalidLength`) and an infinite or NaN value (`NonFiniteInput`) are
/// refused before anything is written. On `NonFiniteOutput` a sum has left the 32-bit
/// range on the way and the row is overwritten: discard it.
pub fn fold_f32(values: &mut [f32], signs: Option<SignRow<'_>>, block: usize) -> Result<(), Error> {
    check(values, signs, block)?;
    if let Some(signs) = signs {
        signs.apply(values);
    }
    turn(values, block)
}

/// The inverse: the matrix, then the signs. It brings a stored row back to the plain
/// basis, as the row of a token after its lookup. Same refusals as [fold_f32].
pub fn unfold_f32(
    values: &mut [f32],
    signs: Option<SignRow<'_>>,
    block: usize,
) -> Result<(), Error> {
    check(values, signs, block)?;
    turn(values, block)?;
    if let Some(signs) = signs {
        signs.apply(values);
    }
    Ok(())
}

fn check(values: &[f32], signs: Option<SignRow<'_>>, block: usize) -> Result<(), Error> {
    if !block.is_power_of_two() {
        return Err(Error::InvalidShape);
    }
    let signed = signs.map_or(true, |signs| signs.len() == values.len());
    if values.is_empty() || values.len() % block != 0 || !signed {
        return Err(Error::InvalidLength);
    }
    match all_finite(values) {
        true => Ok(()),
        false => Err(Error::NonFiniteInput),
    }
}

fn turn(values: &mut [f32], block: usize) -> Result<(), Error> {
    let scale = 1.0 / sqrt_f32(block as f32);
    for group in values.chunks_exact_mut(block) {
        let mut half = 1;
        while half < block {
            for pair in group.chunks_exact_mut(2 * half) {
                let (low, high) = pair.split_at_mut(half);
                for (a, b) in low.iter_mut().zip(high) {
                    (*a, *b) = (*a + *b, *a - *b);
                }
            }
            half *= 2;
        }
        for value in group.iter_mut() {
            *value *= scale;
        }
    }
    match all_finite(values) {
        true => Ok(()),
        false => Err(Error::NonFiniteOutput),
    }
}
