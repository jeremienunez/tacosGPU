//! Borrow a GGML Q1_0 tensor payload (type 41) from a little-endian GGUF.
//! The caller supplies the validated byte range, row count and row width.
//! q1_panel.rs holds the opt-in projection of four rows at a time.
#[path = "q1_panel.rs"]
mod panel;

use crate::Error;

pub const Q1_WEIGHTS: usize = 128;
pub const Q1_BYTES: usize = 18;

/// Convert a finite little-endian IEEE binary16 value into an exact f32.
/// Subnormals are multiples of 2^-24 and fit exactly in f32.
pub(crate) fn scale(bytes: &[u8]) -> Result<f32, Error> {
    let h = u16::from_le_bytes([bytes[0], bytes[1]]);
    let sign = u32::from(h & 0x8000) << 16;
    let exponent = u32::from((h >> 10) & 31);
    let fraction = u32::from(h & 1023);
    match exponent {
        31 => Err(Error::InvalidScale),
        0 => {
            let value = fraction as f32 * (1.0 / 16_777_216.0);
            Ok(f32::from_bits(sign | value.to_bits()))
        }
        _ => Ok(f32::from_bits(sign | ((exponent + 112) << 23) | (fraction << 13))),
    }
}

/// A validated, borrowed row-major Q1_0 matrix. No expanded weight buffer.
#[derive(Debug, Clone, Copy)]
pub struct Q1Matrix<'a> {
    bytes: &'a [u8],
    rows: usize,
    cols: usize,
    stride: usize,
}

impl<'a> Q1Matrix<'a> {
    pub fn byte_len(rows: usize, cols: usize) -> Result<usize, Error> {
        if rows == 0 || cols == 0 || cols % Q1_WEIGHTS != 0 {
            return Err(Error::InvalidShape);
        }
        (cols / Q1_WEIGHTS)
            .checked_mul(Q1_BYTES)
            .and_then(|stride| stride.checked_mul(rows))
            .ok_or(Error::SizeOverflow)
    }

    /// Validates all scales once before exposing the view.
    pub fn new(rows: usize, cols: usize, bytes: &'a [u8]) -> Result<Self, Error> {
        let len = Self::byte_len(rows, cols)?;
        if bytes.len() != len {
            return Err(Error::InvalidLength);
        }
        for block in bytes.chunks_exact(Q1_BYTES) {
            scale(block)?;
        }
        Ok(Self { bytes, rows, cols, stride: len / rows })
    }

    /// Borrow the exact interleaved Q1_0 payload for a device projection.
    pub const fn packed_bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub const fn rows(&self) -> usize {
        self.rows
    }
    pub const fn cols(&self) -> usize {
        self.cols
    }

    /// Decode one row into the caller's scratch space.
    pub fn decode_row(&self, index: usize, output: &mut [f32]) -> Result<(), Error> {
        if index >= self.rows {
            return Err(Error::RowOutOfRange);
        }
        if output.len() != self.cols {
            return Err(Error::InvalidLength);
        }
        let row = &self.bytes[index * self.stride..(index + 1) * self.stride];
        for (block, dst) in row.chunks_exact(Q1_BYTES).zip(output.chunks_exact_mut(Q1_WEIGHTS)) {
            let d = scale(block)?;
            for (i, weight) in dst.iter_mut().enumerate() {
                *weight = if block[2 + i / 8] & (1 << (i % 8)) != 0 { d } else { -d };
            }
        }
        Ok(())
    }

    /// The product of the table by a row of values: one value per row of the
    /// table, with no intermediate row allocation.
    ///
    /// For each row of the table, each weight is multiplied by its value in
    /// 32 bits; the products are added in order in a 64-bit sum, which is
    /// rounded once to 32 bits: the scalar product of the reference runtime.
    /// A sum that leaves the 32-bit range on the way and comes back is a
    /// result like another.
    ///
    /// Bad lengths (`InvalidLength`) and an infinite or NaN value
    /// (`NonFiniteInput`) are refused before anything is written. On
    /// `NonFiniteOutput` a product or a sum has left the 32-bit range and the
    /// output may be partly written: discard it.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        if input.len() != self.cols || output.len() != self.rows {
            return Err(Error::InvalidLength);
        }
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (row, dst) in self.bytes.chunks_exact(self.stride).zip(output.iter_mut()) {
            let mut sum = 0.0_f64;
            for (block, xs) in row.chunks_exact(Q1_BYTES).zip(input.chunks_exact(Q1_WEIGHTS)) {
                let d = scale(block)?;
                for (&bits, chunk) in block[2..].iter().zip(xs.chunks_exact(8)) {
                    for (bit, &x) in chunk.iter().enumerate() {
                        let weight = if bits & (1 << bit) != 0 { d } else { -d };
                        sum += f64::from(weight * x);
                    }
                }
            }
            let dot = sum as f32;
            if !dot.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *dst = dot;
        }
        Ok(())
    }

    /// The same view, over scales that the caller has already walked. Kept
    /// inside the crate: the weights of a model walk every scale once, at
    /// reading, then give the tables of a block without walking them again.
    pub(crate) fn over_walked_scales(
        rows: usize,
        cols: usize,
        bytes: &'a [u8],
    ) -> Result<Self, Error> {
        let len = Self::byte_len(rows, cols)?;
        if bytes.len() != len {
            return Err(Error::InvalidLength);
        }
        Ok(Self { bytes, rows, cols, stride: len / rows })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Q1Matrix, Q1_BYTES};

    type View<'a> = Result<Q1Matrix<'a>, Error>;

    fn walked(rows: usize, cols: usize, bytes: &[u8]) -> View<'_> {
        Q1Matrix::over_walked_scales(rows, cols, bytes)
    }

    /// `over_walked_scales` is kept inside the crate and is only given the
    /// payload of a tensor, whose length the reader has checked: no scenario
    /// reaches its refusals. They are held here.
    #[test]
    fn a_view_over_walked_scales_keeps_the_sizes_of_the_view() {
        let mut bytes = [0_u8; 2 * Q1_BYTES];
        bytes[..2].copy_from_slice(&0x3c00_u16.to_le_bytes());
        bytes[2] = 1;
        let mut rows = [[7.0_f32; 128]; 2];
        for view in [walked(2, 128, &bytes), Q1Matrix::new(2, 128, &bytes)] {
            let view = view.expect("two rows of one block");
            assert_eq!(view.packed_bytes(), &bytes);
            assert_eq!(view.packed_bytes().as_ptr(), bytes.as_ptr());
            assert_eq!(view.stripe(1, 1).unwrap().packed_bytes(), &bytes[Q1_BYTES..]);
            assert_eq!((view.rows(), view.cols()), (2, 128));
            assert_eq!(view.decode_row(0, &mut rows[0]), Ok(()));
            assert_eq!(view.decode_row(1, &mut rows[1]), Ok(()));
            assert_eq!((rows[0][0], rows[0][1], rows[0][127]), (1.0, -1.0, -1.0));
            assert!(rows[1].iter().all(|weight| weight.to_bits() == (-0.0_f32).to_bits()));
        }
        for len in [0, Q1_BYTES, 2 * Q1_BYTES - 1] {
            assert_eq!(walked(2, 128, &bytes[..len]).err(), Some(Error::InvalidLength), "{len}");
        }
        assert_eq!(walked(1, 128, &bytes).err(), Some(Error::InvalidLength));
        assert_eq!(walked(2, 127, &bytes).err(), Some(Error::InvalidShape));
        assert_eq!(walked(0, 128, &bytes).err(), Some(Error::InvalidShape));
        // The one difference: a scale that is no number is not looked for.
        bytes[Q1_BYTES..Q1_BYTES + 2].copy_from_slice(&0x7e00_u16.to_le_bytes());
        assert_eq!(Q1Matrix::new(2, 128, &bytes).err(), Some(Error::InvalidScale));
        let unwalked = walked(2, 128, &bytes).expect("the scales are not walked");
        assert_eq!(unwalked.decode_row(0, &mut rows[0]), Ok(()));
        assert_eq!(unwalked.decode_row(1, &mut rows[1]), Err(Error::InvalidScale));
    }
}
