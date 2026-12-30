//! The reference product of a PTQ1_0 table by a row of values.
use super::{block_scale, unpack, Ptq1Matrix, PTQ1_BYTES, PTQ1_WEIGHTS};
use crate::Error;

impl Ptq1Matrix<'_> {
    /// The product of the table by a row of values: one value per row of the table, with
    /// no intermediate row allocation.
    ///
    /// For each row of the table, each weight is multiplied by its value in 32 bits; the
    /// products are added in the order of the columns in a 64-bit sum, which is rounded
    /// once to 32 bits: the scalar product of the reference runtime. A sum that leaves
    /// the 32-bit range on the way and comes back is a result like another.
    ///
    /// Bad lengths (`InvalidLength`) and an infinite or NaN value (`NonFiniteInput`) are
    /// refused before anything is written. On `NonFiniteOutput` a product or a sum has
    /// left the 32-bit range and the output may be partly written: discard it.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        if input.len() != self.cols || output.len() != self.rows {
            return Err(Error::InvalidLength);
        }
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (row, dst) in self.bytes.chunks_exact(self.stride).zip(output.iter_mut()) {
            let mut sum = 0.0_f64;
            for (block, xs) in row.chunks_exact(PTQ1_BYTES).zip(input.chunks_exact(PTQ1_WEIGHTS)) {
                let d = block_scale(block)?;
                for (trit, &x) in unpack(block).into_iter().zip(xs) {
                    sum += f64::from(f32::from(trit) * d * x);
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
}
