//! Borrow a GGML Q1_0 tensor payload (type 41) from a little-endian GGUF.
//! The caller supplies the validated byte range, row count and row width.
use crate::Error;

pub const Q1_WEIGHTS: usize = 128;
pub const Q1_BYTES: usize = 18;

/// Convert a finite little-endian IEEE binary16 value into an exact f32.
/// Subnormals are multiples of 2^-24 and fit exactly in f32.
fn scale(bytes: &[u8]) -> Result<f32, Error> {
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

    /// Scalar F32 projection in row order, with no intermediate row allocation.
    /// On numerical overflow, discard any partially written output.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        if input.len() != self.cols || output.len() != self.rows {
            return Err(Error::InvalidLength);
        }
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (row, dst) in self.bytes.chunks_exact(self.stride).zip(output.iter_mut()) {
            let mut dot = 0.0_f32;
            for (block, xs) in row.chunks_exact(Q1_BYTES).zip(input.chunks_exact(Q1_WEIGHTS)) {
                let d = scale(block)?;
                for (&bits, chunk) in block[2..].iter().zip(xs.chunks_exact(8)) {
                    for (bit, &x) in chunk.iter().enumerate() {
                        let weight = if bits & (1 << bit) != 0 { d } else { -d };
                        dot += weight * x;
                    }
                }
            }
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
