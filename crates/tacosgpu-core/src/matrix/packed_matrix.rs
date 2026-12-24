//! The borrowed matrix and the validation of its bytes and scales.
use super::format::{div_ceil, Format, GROUP_SIZE};
use crate::Error;

/// Borrowed packed weights, no copy. Each row begins on a byte boundary.
/// Scale layout: row-major f32, one nonnegative finite scale per 32 weights,
/// including a partial final group. Unused high bits of a row's last byte are zero.
#[derive(Debug, Clone, Copy)]
pub struct PackedMatrix<'a> {
    pub(super) format: Format,
    rows: usize,
    pub(super) cols: usize,
    row_bytes: usize,
    pub(super) groups: usize,
    bytes: &'a [u8],
    pub(super) scales: &'a [f32],
}

pub(super) fn scales_valid(scales: &[f32]) -> bool {
    scales.iter().all(|v| v.is_finite() && *v >= 0.0)
}

impl<'a> PackedMatrix<'a> {
    pub fn new(
        format: Format,
        rows: usize,
        cols: usize,
        bytes: &'a [u8],
        scales: &'a [f32],
    ) -> Result<Self, Error> {
        if rows == 0 || cols == 0 {
            return Err(Error::InvalidShape);
        }
        let row_bytes = div_ceil(cols, format.per_byte());
        let groups = div_ceil(cols, GROUP_SIZE);
        let expected_bytes = rows.checked_mul(row_bytes).ok_or(Error::SizeOverflow)?;
        let expected_scales = rows.checked_mul(groups).ok_or(Error::SizeOverflow)?;
        if bytes.len() != expected_bytes || scales.len() != expected_scales {
            return Err(Error::InvalidLength);
        }
        if !scales_valid(scales) {
            return Err(Error::InvalidScale);
        }
        for row in bytes.chunks_exact(row_bytes) {
            let tail = cols % format.per_byte();
            if tail != 0 && row[row_bytes - 1] >> (tail * format.bits()) != 0 {
                return Err(Error::InvalidPadding);
            }
            if format == Format::Ternary {
                // Both bits set at the same position indicates a reserved code.
                if row.iter().any(|&b| (b & (b >> 1) & 0x55) != 0) {
                    return Err(Error::InvalidCode);
                }
            }
        }
        Ok(Self { format, rows, cols, row_bytes, groups, bytes, scales })
    }

    pub const fn rows(&self) -> usize {
        self.rows
    }
    pub const fn cols(&self) -> usize {
        self.cols
    }
    pub const fn activation_blocks(&self) -> usize {
        self.groups
    }

    pub(super) fn check_lengths(&self, input: usize, output: usize) -> Result<(), Error> {
        if input != self.cols || output != self.rows {
            return Err(Error::InvalidLength);
        }
        Ok(())
    }

    pub(super) fn row(&self, index: usize) -> &[u8] {
        let start = index * self.row_bytes;
        &self.bytes[start..start + self.row_bytes]
    }
}
