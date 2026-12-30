//! The product of a PTQ1_0 table by a row, through sums kept for each byte of digits.
use super::digits::{spot, BYTE_VALUES, PLACES, TRITS};
use super::{block_scale, Ptq1Matrix, PTQ1_BYTES, PTQ1_SUMS, PTQ1_WEIGHTS};
use crate::Error;

/// The largest magnitude of a finite binary16 scale: (2 - 2^-10) * 2^15.
const LARGEST_SCALE: f64 = 65504.0;
/// The share of the 32-bit range left to the rounding of the two products.
const ROOM: f64 = 2.0;

impl Ptq1Matrix<'_> {
    /// The length of the row that [Self::gemv_sums_f32] borrows for its sums.
    pub const fn sums_len(&self) -> usize {
        self.cols / PTQ1_WEIGHTS * PTQ1_SUMS
    }

    /// The same product as [Self::gemv_f32], with the same refusals, in fewer steps.
    ///
    /// A byte of digits selects five columns, and takes 256 values: for each block of
    /// 128 columns, `sums` receives what each value of each of its 26 bytes adds, in 32
    /// bits. A row of the table then reads 26 sums a block, adds them in 64 bits and
    /// multiplies by the scale of the block. On whole numbers the result is the word of
    /// [Self::gemv_f32]; otherwise the two differ by the rounding of the sums of five
    /// values: the bound `ternary_sums` of fixtures/hybrid/tolerances.tsv.
    ///
    /// The two products give the same verdict. While the magnitudes of the row, times the
    /// largest scale of the format, stay within half the 32-bit range, no product and no
    /// sum of either can leave it. Beyond, [Self::gemv_f32] computes the result, and
    /// `sums` is left as it was.
    pub fn gemv_sums_f32(
        &self,
        input: &[f32],
        sums: &mut [f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        if input.len() != self.cols || output.len() != self.rows || sums.len() != self.sums_len() {
            return Err(Error::InvalidLength);
        }
        let mut size = 0.0_f64;
        for &x in input {
            if !x.is_finite() {
                return Err(Error::NonFiniteInput);
            }
            size += f64::from(f32::from_bits(x.to_bits() & (u32::MAX >> 1)));
        }
        if size * LARGEST_SCALE * ROOM > f64::from(f32::MAX) {
            return self.gemv_f32(input, output);
        }
        for (table, xs) in sums.chunks_exact_mut(PTQ1_SUMS).zip(input.chunks_exact(PTQ1_WEIGHTS)) {
            fill(table, xs);
        }
        for (row, dst) in self.bytes.chunks_exact(self.stride).zip(output.iter_mut()) {
            let mut sum = 0.0_f64;
            for (block, table) in row.chunks_exact(PTQ1_BYTES).zip(sums.chunks_exact(PTQ1_SUMS)) {
                let mut part = 0.0_f64;
                for (&byte, place) in block[..PLACES].iter().zip(table.chunks_exact(BYTE_VALUES)) {
                    part += f64::from(place[usize::from(byte)]);
                }
                sum += part * f64::from(block_scale(block)?);
            }
            *dst = sum as f32;
        }
        Ok(())
    }
}

/// What each value of each byte of digits adds, for one block of 128 columns.
fn fill(table: &mut [f32], xs: &[f32]) {
    for (place, sums) in table.chunks_exact_mut(BYTE_VALUES).enumerate() {
        let (digits, first, between) = spot(place);
        for (trits, sum) in TRITS.iter().zip(sums.iter_mut()) {
            let mut value = 0.0_f32;
            for (n, &trit) in trits[..digits].iter().enumerate() {
                value += f32::from(trit) * xs[first + between * n];
            }
            *sum = value;
        }
    }
}
