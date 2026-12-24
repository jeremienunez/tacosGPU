//! The F32 reference product and the exact int8 reference.
use super::format::GROUP_SIZE;
use super::packed_matrix::{scales_valid, PackedMatrix};
use crate::Error;

impl PackedMatrix<'_> {
    /// F32 scalar reference. No per-call heap allocation.
    /// On NonFiniteOutput the output may have been partially written; discard it.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        self.check_lengths(input.len(), output.len())?;
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (r, out) in output.iter_mut().enumerate() {
            let row = self.row(r);
            let mut total = 0.0_f32;
            for (g, values) in input.chunks(GROUP_SIZE).enumerate() {
                let mut sum = 0.0_f32;
                for (i, &v) in values.iter().enumerate() {
                    sum += self.format.decode(row, g * GROUP_SIZE + i) as f32 * v;
                }
                total += sum * self.scales[r * self.groups + g];
            }
            if !total.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *out = total;
        }
        Ok(())
    }

    pub(super) fn validate_i8(
        &self,
        input: &[i8],
        activation_scales: &[f32],
        output: &[f32],
    ) -> Result<(), Error> {
        self.check_lengths(input.len(), output.len())?;
        if activation_scales.len() != self.groups {
            return Err(Error::InvalidLength);
        }
        if !scales_valid(activation_scales) {
            return Err(Error::InvalidScale);
        }
        Ok(())
    }

    /// Exact integer dot oracle, one combined scale per block.
    pub fn gemv_i8_reference(
        &self,
        input: &[i8],
        activation_scales: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.validate_i8(input, activation_scales, output)?;
        for (r, out) in output.iter_mut().enumerate() {
            let row = self.row(r);
            let mut total = 0.0_f32;
            for (g, values) in input.chunks(GROUP_SIZE).enumerate() {
                let dot: i32 = values
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| self.format.decode(row, g * GROUP_SIZE + i) * i32::from(v))
                    .sum();
                total += (dot as f32 * self.scales[r * self.groups + g]) * activation_scales[g];
            }
            if !total.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *out = total;
        }
        Ok(())
    }
}
