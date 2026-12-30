//! Borrow a GGML PTQ1_0 tensor payload (type 143) from a little-endian GGUF.
//! A block holds 128 weights among -1, 0 and +1 in 28 bytes: 24 bytes of five base-3
//! digits, 2 bytes of four, then one binary16 scale. digits.rs says where each digit is;
//! product.rs and sums.rs multiply the table by a row. docs/HYBRID.md gives the format.
mod digits;
mod product;
mod sums;

use crate::q1::scale;
use crate::Error;
use digits::{unpack, BYTE_VALUES, PLACES};

pub const PTQ1_WEIGHTS: usize = 128;
pub const PTQ1_BYTES: usize = 28;
/// The sums that [Ptq1Matrix::gemv_sums_f32] keeps for each block of 128 columns: one
/// for each value of each byte of digits.
pub const PTQ1_SUMS: usize = PLACES * BYTE_VALUES;

/// The scale of a block: its last two bytes.
fn block_scale(block: &[u8]) -> Result<f32, Error> {
    scale(&block[PLACES..])
}

/// A validated, borrowed row-major PTQ1_0 matrix. No expanded weight buffer.
#[derive(Debug, Clone, Copy)]
pub struct Ptq1Matrix<'a> {
    bytes: &'a [u8],
    rows: usize,
    cols: usize,
    stride: usize,
}

impl<'a> Ptq1Matrix<'a> {
    pub fn byte_len(rows: usize, cols: usize) -> Result<usize, Error> {
        if rows == 0 || cols == 0 || cols % PTQ1_WEIGHTS != 0 {
            return Err(Error::InvalidShape);
        }
        (cols / PTQ1_WEIGHTS)
            .checked_mul(PTQ1_BYTES)
            .and_then(|stride| stride.checked_mul(rows))
            .ok_or(Error::SizeOverflow)
    }

    /// Validates all scales once before exposing the view: an infinite scale or one that
    /// is no number is refused. Every byte of digits is read: none is malformed.
    pub fn new(rows: usize, cols: usize, bytes: &'a [u8]) -> Result<Self, Error> {
        let len = Self::byte_len(rows, cols)?;
        if bytes.len() != len {
            return Err(Error::InvalidLength);
        }
        for block in bytes.chunks_exact(PTQ1_BYTES) {
            block_scale(block)?;
        }
        Ok(Self { bytes, rows, cols, stride: len / rows })
    }

    /// The same view over a payload whose scales were all read once already: the
    /// weights of a file are checked when they are bound, not at every token.
    pub(crate) fn over_walked_scales(rows: usize, cols: usize, bytes: &'a [u8]) -> Option<Self> {
        let len = Self::byte_len(rows, cols).ok().filter(|&len| len == bytes.len())?;
        Some(Self { bytes, rows, cols, stride: len / rows })
    }

    /// Borrow the exact PTQ1_0 payload for a device projection.
    pub const fn packed_bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub const fn rows(&self) -> usize {
        self.rows
    }
    pub const fn cols(&self) -> usize {
        self.cols
    }

    /// Borrow a nonempty contiguous group of already validated rows.
    /// No scale is reread. The returned view borrows the same model file.
    pub fn stripe(&self, first: usize, rows: usize) -> Result<Self, Error> {
        if rows == 0 || first >= self.rows || rows > self.rows - first {
            return Err(Error::RowOutOfRange);
        }
        // Each endpoint is within the byte length verified at construction.
        let bytes = &self.bytes[first * self.stride..(first + rows) * self.stride];
        Ok(Self { rows, bytes, ..*self })
    }

    /// Decode one row into the caller's scratch space: each weight is its digit, less
    /// one, times the scale of its block.
    pub fn decode_row(&self, index: usize, output: &mut [f32]) -> Result<(), Error> {
        if index >= self.rows {
            return Err(Error::RowOutOfRange);
        }
        if output.len() != self.cols {
            return Err(Error::InvalidLength);
        }
        let row = &self.bytes[index * self.stride..(index + 1) * self.stride];
        for (block, dst) in row.chunks_exact(PTQ1_BYTES).zip(output.chunks_exact_mut(PTQ1_WEIGHTS))
        {
            let d = block_scale(block)?;
            for (weight, trit) in dst.iter_mut().zip(unpack(block)) {
                *weight = f32::from(trit) * d;
            }
        }
        Ok(())
    }
}
